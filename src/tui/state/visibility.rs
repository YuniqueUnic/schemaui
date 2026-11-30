use std::{
    cell::OnceCell,
    collections::{BTreeMap, HashMap},
};

use serde_json::Value;

use crate::ui_ast::{VisibleWhen, VisibleWhenOp};

use super::{FieldCoercionError, FieldState, FormState, SectionState};

type CurrentValue = Result<Option<Value>, FieldCoercionError>;

#[derive(Default)]
struct Controller<'a> {
    fields: Vec<&'a FieldState>,
    value: OnceCell<CurrentValue>,
}

/// Index only the paths consulted by visibility rules. The immutable borrow
/// lasts for one batch, so hosts can rearrange public form fields between draws.
pub(super) struct Visibility<'a> {
    form: &'a FormState,
    sections: HashMap<&'a [String], Vec<&'a VisibleWhen>>,
    controllers: BTreeMap<Vec<String>, Controller<'a>>,
}

fn controller(path: &[String], rule: &VisibleWhen) -> Vec<String> {
    let mut sibling = path[..path.len().saturating_sub(1)].to_vec();
    sibling.push(rule.field.clone());
    sibling
}

impl<'a> Visibility<'a> {
    pub(super) fn new(form: &'a FormState) -> Self {
        let mut index = Self {
            form,
            sections: HashMap::new(),
            controllers: BTreeMap::new(),
        };
        for section in form.iter_sections() {
            if let Some(rule) = &section.presentation.visible_when
                && !section.path.is_empty()
            {
                index.sections.entry(&section.path).or_default().push(rule);
                index
                    .controllers
                    .entry(controller(&section.path, rule))
                    .or_default();
            }
            for field in &section.fields {
                if let Some(rule) = &field.schema.presentation.visible_when {
                    index
                        .controllers
                        .entry(controller(&field.schema.path, rule))
                        .or_default();
                }
            }
        }
        if index.controllers.is_empty() {
            return index;
        }
        // Preserve document edit order for overlapping parent and child fields.
        for field in form.iter_sections().flat_map(|section| &section.fields) {
            let path = &field.schema.path;
            for end in 0..path.len() {
                if let Some(target) = index.controllers.get_mut(&path[..end]) {
                    target.fields.push(field);
                }
            }
            for (target, group) in index.controllers.range_mut(path.clone()..) {
                if !target.starts_with(path) {
                    break;
                }
                group.fields.push(field);
            }
        }
        index
    }

    pub(super) fn field(&self, field: &FieldState) -> bool {
        self.path(&field.schema.path)
            && field
                .schema
                .presentation
                .visible_when
                .as_ref()
                .is_none_or(|rule| self.matches(&field.schema.path, rule))
    }

    pub(super) fn path(&self, path: &[String]) -> bool {
        self.sections.is_empty()
            || (1..=path.len()).all(|end| {
                self.sections
                    .get(&path[..end])
                    .into_iter()
                    .flatten()
                    .all(|rule| self.matches(&path[..end], rule))
            })
    }

    fn matches(&self, path: &[String], rule: &VisibleWhen) -> bool {
        let target = controller(path, rule);
        let queried;
        let value = if let Some(group) = self.controllers.get(&target) {
            group.value.get_or_init(|| {
                self.form
                    .value_at_field_path(&target, group.fields.iter().copied())
            })
        } else {
            // field_is_visible also accepts a caller-supplied field.
            queried = self.form.value_at_field_path(
                &target,
                self.form
                    .iter_sections()
                    .flat_map(|section| &section.fields),
            );
            &queried
        };
        // A malformed controller must leave dependents available for correction.
        let Ok(value) = value else {
            return true;
        };
        match rule.op {
            VisibleWhenOp::Equals => value.as_ref() == Some(&rule.value),
            VisibleWhenOp::Contains => value
                .as_ref()
                .and_then(Value::as_array)
                .is_some_and(|items| items.contains(&rule.value)),
        }
    }

    pub(super) fn focusable(&self, section: &SectionState) -> bool {
        self.path(&section.path)
            && (section.presentation.content.is_some()
                || section.fields.iter().any(|field| self.field(field)))
    }
}

impl FormState {
    pub fn field_is_visible(&self, field: &FieldState) -> bool {
        Visibility::new(self).field(field)
    }

    pub fn section_is_visible(&self, section: &SectionState) -> bool {
        Visibility::new(self).path(&section.path)
    }

    pub fn visible_field_indices(&self) -> Vec<usize> {
        let visibility = Visibility::new(self);
        self.active_section()
            .into_iter()
            .flat_map(|section| section.fields.iter().enumerate())
            .filter_map(|(index, field)| visibility.field(field).then_some(index))
            .collect()
    }

    pub fn visible_root_indices(&self) -> Vec<usize> {
        let visibility = Visibility::new(self);
        self.roots
            .iter()
            .enumerate()
            .filter_map(|(index, root)| {
                root.sections
                    .iter()
                    .any(|section| visibility.path(&section.path))
                    .then_some(index)
            })
            .collect()
    }

    pub fn visible_section_indices(&self) -> Vec<usize> {
        let visibility = Visibility::new(self);
        self.roots
            .get(self.root_index())
            .into_iter()
            .flat_map(|root| root.sections.iter().enumerate())
            .filter_map(|(index, section)| visibility.path(&section.path).then_some(index))
            .collect()
    }
}
