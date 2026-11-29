//! Charts an agent's change left undrawn, told back to the agent.
//!
//! The render worker lists the deck's charts it could not draw, a placeholder frame in their
//! place; an agent `apply` gets a notice naming those it broke or touched, and `report` those
//! the turn touched, so the agent fixes them instead of reporting a broken slide.

use std::collections::HashSet;

use oku_slides_render::UndrawnChart;
use oku_slides_render_worker::RemoteCompiled;

use super::turn_touches::Touch;
use crate::Session;

impl Session {
    /// The ids of the charts the installed render could not draw.
    pub(crate) fn undrawn_chart_ids(&self) -> HashSet<String> {
        self.undrawn_charts().map(|c| c.element.clone()).collect()
    }

    /// After an agent's `apply`: a notice naming the charts it left undrawn, those drawn
    /// `before` it and those it `touched`.
    pub(crate) fn notice_undrawn_charts(&mut self, before: &HashSet<String>, touched: &[Touch]) {
        let touched: HashSet<&str> = touched.iter().map(|t| t.element.as_str()).collect();
        let lines: Vec<String> = self
            .undrawn_charts()
            .filter(|c| !before.contains(&c.element) || touched.contains(c.element.as_str()))
            .map(|c| self.undrawn_line(c))
            .collect();
        if !lines.is_empty() {
            self.set_notice(lines.join("\n"));
        }
    }

    /// One line per chart `turn` touched that the installed render could not draw.
    #[must_use]
    pub fn undrawn_in_turn(&self, turn: u32) -> Vec<String> {
        let touched: HashSet<&str> = self.turn_touches.touches(turn).iter().map(|t| t.element.as_str()).collect();
        self.undrawn_charts().filter(|c| touched.contains(c.element.as_str())).map(|c| self.undrawn_line(c)).collect()
    }

    fn undrawn_charts(&self) -> impl Iterator<Item = &UndrawnChart> {
        self.compiled.iter().flat_map(RemoteCompiled::undrawn_charts)
    }

    /// The line naming `chart`, its slide and why it is not drawn.
    fn undrawn_line(&self, chart: &UndrawnChart) -> String {
        let deck = self.doc.sources.deck();
        let slide = deck.slides.iter().find(|s| s.locate(&chart.element).is_some()).map_or("", |s| s.id.as_str());
        self.localizer.tr_with(
            "session-agent-chart-undrawn",
            &[
                ("element", chart.element.clone().into()),
                ("slide", slide.to_owned().into()),
                ("reason", chart.reason.clone().into()),
            ],
        )
    }
}

#[cfg(test)]
#[path = "undrawn_tests.rs"]
mod undrawn_tests;
