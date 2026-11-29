//! The host-element surface: a deck element's settings at its current values.
//!
//! The interface fetches it (`element_panel`) and renders it in the inspector; its writes
//! (`element_param`, `element_list`, `element_bind`) are core ops, one undo step each.

use oku_slides_a2ui::{DataChoice, ListData};
use oku_slides_core::{ListBinding, ListOp, Op, OpError, ParamType, ParamValue, Target, list_bind_choices};
use oku_slides_data::DataId;
use serde_json::Value;
use snafu::ResultExt;

use crate::agent::Surface;
use crate::agent::bounds::label;
use crate::agent::forms::{ListHeader, params_with};
use crate::data_list::data_users;
use crate::error::PrepareSnafu;
use crate::panel::HostParams;
use crate::param_fields::param_label;
use crate::{Result, Session};

/// Surface of the selected element's settings.
pub(crate) const HOST_ELEMENT: &str = "host-element";

impl Session {
    /// Settings of `element` on `slide`; `None` outside an editable deck or for an unknown element.
    ///
    /// A bound list shows its items (`list_read`), an empty one as empty rather than the schema's
    /// default, under a header naming its data, the views sharing it and the data it can switch
    /// to. A list over a query data shows its items read-only; a pending one (base cells not read
    /// yet) or one whose data is gone has nothing to edit: a note in place of its field
    /// (`session-element-param-pending`, `session-element-param-data-missing`).
    pub(crate) fn element_panel(&self, slide: &str, element: &str) -> Option<Surface> {
        self.ensure_editable().ok()?;
        let read = self.list_read();
        let stored = self.doc.sources.deck().slide(slide)?.locate(element)?.element;
        let mut values = read.deck.slide(slide)?.locate(element)?.element.params.clone();
        let schema = self.registry.get(&stored.kind)?;
        let bound: Vec<(&str, ListBinding)> = stored
            .params
            .iter()
            .filter_map(|(k, v)| match v {
                ParamValue::Value(v) => ListBinding::from_value(v).map(|b| (k, b)),
                _ => None,
            })
            .collect();
        for &(name, _) in &bound {
            if values.get(name).is_none() && !read.is_pending(slide, element, name) {
                values.set(name, ParamValue::List(Vec::new()));
            }
        }
        let mut p = HostParams::from_schema(schema, &values, slide, "session-widget-params", true, &self.localizer);
        for &(name, ref binding) in &bound {
            if read.is_pending(slide, element, name) {
                let Some(at) = p.keys.iter().position(|k| k == name) else { continue };
                p.keys.remove(at);
                p.spec.fields.remove(at);
                let Some(param) = schema.param(name) else { continue };
                let shown = param_label(&schema.name, param, &self.localizer);
                p.notes.push(self.localizer.tr_with("session-element-param-pending", &[("name", shown.into())]));
                continue;
            }
            let Some(param) = schema.param(name) else { continue };
            let item = match &param.ty {
                ParamType::List { item, .. } => item.as_slice(),
                _ => continue,
            };
            // The stored deck: the read one holds the items in place of the bindings.
            let deck = self.doc.sources.deck();
            let Some(data) = deck.data.get(&binding.data) else {
                // A binding a merge left without its data: nothing to show nor edit, a note says why.
                let Some(at) = p.keys.iter().position(|k| k == name) else { continue };
                p.keys.remove(at);
                p.spec.fields.remove(at);
                let shown = param_label(&schema.name, param, &self.localizer);
                p.notes.push(self.localizer.tr_with("session-element-param-data-missing", &[("name", shown.into())]));
                continue;
            };
            // Bounded as the UI schema allows; the current data always stays among the choices.
            let mut ids = list_bind_choices(deck, item, Some(binding));
            if ids.len() > ListData::CHOICES_MAX {
                ids.retain(|id| *id != binding.data);
                ids.truncate(ListData::CHOICES_MAX - 1);
                ids.push(binding.data.clone());
            }
            let choices = ids
                .into_iter()
                .filter_map(|id| deck.data.get(&id).map(|d| (id, d)))
                .map(|(id, d)| DataChoice { id: id.as_str().to_owned(), name: d.name.clone(), label: d.label.clone() })
                .collect();
            let users = data_users(deck, &binding.data, &self.localizer);
            p.lists.push(ListHeader {
                key: name.to_owned(),
                // The unique name: the UI finds the current data among `choices` by it.
                name: data.name.clone(),
                view_count: u32::try_from(users.len()).unwrap_or(u32::MAX),
                views: users.into_iter().take(ListData::VIEWS_MAX).map(|u| u.label).collect(),
                choices,
                read_only: read.is_derived(slide, element, name),
            });
        }
        Some(params_with(HOST_ELEMENT, &p.spec, &p.extras(), &self.slide_palette(), &self.localizer))
    }

    /// Sets `key` of `element`; core validates the param and its value. One undo step.
    ///
    /// `null` removes the param (`SetParam` semantics): the widget's default applies.
    pub(crate) fn element_param(&mut self, slide: &str, element: &str, key: &str, value: Value) -> Result<()> {
        let target = Target { slide: slide.to_owned(), element: Some(element.to_owned()) };
        let name = self.element_param_label(slide, element, key);
        let op = Op::SetParam { target, param: key.to_owned(), value };
        self.apply(&name, vec![op], None)
    }

    /// Applies one list change to `key` of `element` (`key` may be `param/item/column`). One undo step.
    pub(crate) fn element_list(&mut self, slide: &str, element: &str, key: &str, change: ListOp) -> Result<()> {
        let target = Target { slide: slide.to_owned(), element: Some(element.to_owned()) };
        let name = self.element_param_label(slide, element, key);
        let op = Op::EditList { target, param: key.to_owned(), change };
        self.apply(&name, vec![op], None)
    }

    /// Binds the list `key` of `element` to the deck data `data` (`bind_data`). One undo step.
    pub(crate) fn element_bind(&mut self, slide: &str, element: &str, key: &str, data: &str) -> Result<()> {
        let target = Target { slide: slide.to_owned(), element: Some(element.to_owned()) };
        let data = DataId::try_from(data.to_owned()).map_err(OpError::from).context(PrepareSnafu)?;
        let op = Op::BindData { target, param: key.to_owned(), data, columns: None };
        self.apply_folding(&self.localizer.tr("session-undo-data-bind"), vec![op], None)
    }

    /// The `agent-undo-param` label with the param's label, or its raw key if the param is unknown.
    fn element_param_label(&self, slide: &str, element: &str, key: &str) -> String {
        let head = key.split('/').next().unwrap_or(key);
        let found = self
            .doc
            .sources
            .deck()
            .slide(slide)
            .and_then(|s| s.locate(element))
            .and_then(|located| self.registry.get(&located.element.kind))
            .and_then(|schema| schema.param(head).map(|p| param_label(&schema.name, p, &self.localizer)));
        let shown = label(&found.unwrap_or_else(|| key.to_owned()));
        self.localizer.tr_with("agent-undo-param", &[("label", shown.into())])
    }
}

#[cfg(test)]
#[path = "element_panel_tests.rs"]
mod element_panel_tests;
