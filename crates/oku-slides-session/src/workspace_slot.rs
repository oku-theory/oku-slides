//! La session d'un onglet, relue seulement quand on s'en sert.
//!
//! Reprise, un onglet dort ([`Slot::Dormant`]) : sa barre vient de
//! `workspace.json`, sa session n'est relue qu'à sa première requête, sous
//! son seul verrou (jamais celui de l'espace de travail).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use oku_slides_core::UsageRecord;

use crate::deck_pack_link::LinkSpec;
use crate::error::{Result, UnknownTabSnafu, WrongDocumentSnafu};
use crate::resume::Resumed;
use crate::tab_document::DeckView;
use crate::views::TabInfo;
use crate::{Fonts, Platform, Session, TabDocument};

/// Ce qu'il faut pour relire la session d'un onglet endormi.
pub(super) struct Dormant {
    /// Dossier de reprise de l'onglet (`tabs/<id>`).
    pub(super) dir: PathBuf,
    /// Son titre enregistré, que nomme l'avis d'un état mis de côté.
    pub(super) title: String,
    /// The document `workspace.json` cached for it: a theme tab must hold it.
    pub(super) document: TabDocument,
    /// A notice the resume left for this tab, shown once it wakes.
    pub(super) notice: Option<String>,
    pub(super) fonts: Fonts,
    pub(super) platform: Platform,
    /// Agent usage of the tabs it counts, held until it wakes (t-1310).
    ///
    /// In memory only: [`Workspace::settle`](super::Workspace::settle) wakes
    /// the deck to keep it; a crash loses it.
    pub(super) usage: Vec<UsageRecord>,
}

impl Dormant {
    /// Relit la session de l'onglet.
    ///
    /// Un état illisible est mis de côté par [`Session::resume`] ; l'onglet
    /// repart d'un deck vierge avec une reprise neuve, et le dit. Un état d'une
    /// version plus ancienne qui avait du travail non enregistré le dit en nommant l'onglet.
    fn wake(&self) -> Result<Session> {
        let mut session = super::tab_session(&self.fonts, &self.platform)?;
        let notice = match session.resume_checked(self.dir.clone(), Some(&self.document)) {
            Resumed::Restored => {
                if let Some(notice) = &self.notice {
                    session.set_notice(notice.clone());
                }
                return Ok(session);
            }
            Resumed::Unreadable => self.platform.localizer.tr("notice-tab-resume-failed"),
            Resumed::Outdated => {
                self.platform.localizer.tr_with("notice-tab-set-aside", &[("name", self.title.as_str().into())])
            }
        };
        if !session.resume_fresh(self.dir.clone()) {
            tracing::warn!(path = %self.dir.display(), "reprise de l'onglet inactive");
        }
        session.set_notice(notice);
        Ok(session)
    }

    /// The session, read back, holding the agent usage queued while it slept.
    ///
    /// The queue is kept when the wake fails: the next one tries again.
    fn wake_with_usage(&mut self) -> Result<Session> {
        let mut session = self.wake()?;
        for record in std::mem::take(&mut self.usage) {
            session.record_usage(record);
        }
        Ok(session)
    }
}

/// La session d'un onglet : prête, endormie, ou fermée pour de bon.
pub(super) enum Slot {
    Ready(Box<Session>),
    Dormant(Box<Dormant>),
    /// Onglet fermé avant d'avoir été relu : plus jamais réveillé, pour ne
    /// pas réécrire le dossier qu'on vient de supprimer.
    Closed(String),
    /// A view of a deck tab ([`DeckView`]), holding no session.
    View(DeckView),
}

impl Slot {
    /// La session, relue d'abord si l'onglet dort (voir [`Dormant::wake`]),
    /// et rendue si elle ne l'a jamais été (démarrage paresseux, `render_fonts`).
    ///
    /// Un état illisible ne retire pas l'onglet. Seul l'échec de
    /// [`Session::unrendered`] le laisse endormi : la requête échoue, la suivante
    /// réessaie. Un premier rendu qui échoue laisse l'onglet prêt mais sans
    /// rendu : la requête échoue, et chacune des suivantes refait ce rendu.
    /// Fermé : `UnknownTab`, comme s'il n'existait plus.
    ///
    /// Private: every way in hands the session its deck-pack links first
    /// ([`Slot::ready_with_links`]).
    fn ready(&mut self) -> Result<&mut Session> {
        match self {
            Self::Ready(session) => {
                session.ensure_rendered()?;
                Ok(session)
            }
            Self::Dormant(dormant) => {
                let session = dormant.wake_with_usage()?;
                *self = Self::Ready(Box::new(session));
                self.ready()
            }
            Self::Closed(id) => Err(UnknownTabSnafu { id: id.clone() }.build().into()),
            Self::View(view) => Err(WrongDocumentSnafu { kind: view.kind() }.build().into()),
        }
    }

    /// The ready session after handing it `links`, plus the tabs it refused.
    ///
    /// An owner deck that refuses a link (its re-seed failed) shows
    /// `notice-tab-resume-failed`; the workspace sets those tabs aside.
    ///
    /// # Errors
    ///
    /// As [`Slot::ready`].
    ///
    /// # Blocking
    ///
    /// As [`Slot::ready`]: wakes and renders the session if needed.
    pub(super) fn ready_with_links(
        &mut self,
        generation: u64,
        links: &[LinkSpec],
    ) -> Result<(&mut Session, Vec<String>)> {
        let session = self.ready()?;
        let refused = session.set_deck_links(generation, links);
        if !refused.is_empty() {
            let notice = session.localizer.tr("notice-tab-resume-failed");
            session.set_notice(notice);
        }
        Ok((session, refused))
    }

    pub(super) fn is_dormant(&self) -> bool {
        matches!(self, Self::Dormant(_))
    }

    /// La session si elle est prête, sans la relire ni la rendre ; `None` : endormie ou fermée.
    pub(super) fn ready_session(&self) -> Option<&Session> {
        match self {
            Self::Ready(session) => Some(session),
            Self::Dormant(_) | Self::Closed(_) | Self::View(_) => None,
        }
    }

    /// Infos à jour d'une session relue ; `None` : endormie, fermée ou une vue.
    pub(super) fn info(&self) -> Option<TabInfo> {
        match self {
            Self::Ready(session) => Some(session.tab_info()),
            Self::Dormant(_) | Self::Closed(_) | Self::View(_) => None,
        }
    }

    /// Attend que la reprise envoyée par la session soit écrite.
    ///
    /// A dormant tab holding queued agent usage wakes first, unrendered, so
    /// its resume keeps the records; after a failed wake they stay queued but are
    /// never written, since the app is quitting (logged).
    pub(super) fn flush(&mut self) {
        if let Self::Dormant(dormant) = self
            && !dormant.usage.is_empty()
        {
            match dormant.wake_with_usage() {
                Ok(session) => *self = Self::Ready(Box::new(session)),
                Err(e) => {
                    tracing::warn!(error = %e.one_line(), "queued agent usage not written: the dormant deck did not wake");
                }
            }
        }
        if let Self::Ready(session) = self {
            session.flush_resume();
        }
    }

    /// Nothing more is written for the resume of tab `id`: it is closed for good.
    ///
    /// A ready session stops its resume, then goes (its lease with it): a stale
    /// `with_session` holding this slot then gets `UnknownTab` instead of writing.
    pub(super) fn stop_resume(&mut self, id: &str) {
        match self {
            Self::Ready(session) => {
                session.stop_resume();
                *self = Self::Closed(id.to_owned());
            }
            Self::Dormant(_) | Self::View(_) => *self = Self::Closed(id.to_owned()),
            Self::Closed(_) => {}
        }
    }
}

pub(super) struct Tab {
    pub(super) session: Arc<Mutex<Slot>>,
    /// Dernières infos connues : la vue se construit sans verrouiller les sessions.
    pub(super) info: TabInfo,
    /// The deck tab that opened this pack tab (memory only).
    pub(super) opener: Option<String>,
}

impl Tab {
    pub(super) fn new(session: Session) -> Self {
        let info = session.tab_info();
        Self { info, session: Arc::new(Mutex::new(Slot::Ready(Box::new(session)))), opener: None }
    }

    /// A view `kind` of a deck tab, with no session to wake.
    pub(super) fn view(kind: DeckView, info: TabInfo) -> Self {
        Self { info, session: Arc::new(Mutex::new(Slot::View(kind))), opener: None }
    }

    /// Un onglet repris qui dort : sa session sera relue à sa première requête.
    pub(super) fn dormant(info: TabInfo, dormant: Dormant) -> Self {
        Self { info, session: Arc::new(Mutex::new(Slot::Dormant(Box::new(dormant)))), opener: None }
    }
}
