use std::{
    collections::{BTreeMap, HashMap},
    sync::OnceLock,
};

use serde_json::Value;

use crate::ui_ast::{VisibleWhen, VisibleWhenOp};

use super::{FieldCoercionError, FieldState, FormState, SectionState};

type CurrentValue = Result<Option<Value>, FieldCoercionError>;

/// A scoped index may span drawing and focus changes. The common form without
/// visibility rules never enumerates its fields to resolve controllers.
#[derive(Clone, Debug, Default)]
pub(super) struct VisibilityIndex {
    sections: HashMap<Vec<String>, Vec<VisibleWhen>>,
    values: OnceLock<BTreeMap<Vec<String>, CurrentValue>>,
}

pub(super) struct Visibility<'a> {
    form: &'a FormState,
    index: std::borrow::Cow<'a, VisibilityIndex>,
}

fn controller(path: &[String], rule: &VisibleWhen) -> Vec<String> {
    let mut sibling = path[..path.len().saturating_sub(1)].to_vec();
    sibling.push(rule.field.clone());
    sibling
}

impl VisibilityIndex {
    fn new(form: &FormState) -> Self {
        let mut index = Self::default();
        for section in form.iter_sections() {
            if let Some(rule) = &section.presentation.visible_when
                && !section.path.is_empty()
            {
                index
                    .sections
                    .entry(section.path.clone())
                    .or_default()
                    .push(rule.clone());
            }
        }
        index
    }

    fn controller_values(&self, form: &FormState) -> BTreeMap<Vec<String>, CurrentValue> {
        let mut groups: BTreeMap<Vec<String>, Vec<&FieldState>> = BTreeMap::new();
        for (path, rules) in &self.sections {
            for rule in rules {
                groups.entry(controller(path, rule)).or_default();
            }
        }
        for field in form.iter_sections().flat_map(|section| &section.fields) {
            if let Some(rule) = &field.schema.presentation.visible_when {
                groups
                    .entry(controller(&field.schema.path, rule))
                    .or_default();
            }
        }
        if groups.is_empty() {
            return BTreeMap::new();
        }
        // Respect edit order when a whole object and one of its children overlap.
        for field in form.iter_sections().flat_map(|section| &section.fields) {
            let path = &field.schema.path;
            for end in 0..path.len() {
                if let Some(group) = groups.get_mut(&path[..end]) {
                    group.push(field);
                }
            }
            for (target, group) in groups.range_mut(path.clone()..) {
                if !target.starts_with(path) {
                    break;
                }
                group.push(field);
            }
        }
        groups
            .into_iter()
            .map(|(path, fields)| {
                let value = form.value_at_field_path(&path, fields);
                (path, value)
            })
            .collect()
    }
}

impl<'a> Visibility<'a> {
    pub(super) fn new(form: &'a FormState) -> Self {
        let index = match &form.visibility_cache {
            Some(cache) => {
                std::borrow::Cow::Borrowed(cache.get_or_init(|| VisibilityIndex::new(form)))
            }
            None => std::borrow::Cow::Owned(VisibilityIndex::new(form)),
        };
        Self { form, index }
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
        self.index.sections.is_empty()
            || (1..=path.len()).all(|end| {
                self.index
                    .sections
                    .get(&path[..end])
                    .into_iter()
                    .flatten()
                    .all(|rule| self.matches(&path[..end], rule))
            })
    }

    fn matches(&self, path: &[String], rule: &VisibleWhen) -> bool {
        let target = controller(path, rule);
        let queried;
        let values = self
            .index
            .values
            .get_or_init(|| self.index.controller_values(self.form));
        let value = if let Some(value) = values.get(&target) {
            value
        } else {
            // Public queries can also supply a field outside the form's tree.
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
    /// The app owns its forms for one input or draw. Outside that interval
    /// public callers may freely rearrange roots or change field values.
    pub(crate) fn begin_visibility_batch(&mut self) {
        self.visibility_cache = Some(OnceLock::new());
    }

    pub(crate) fn end_visibility_batch(&mut self) {
        self.visibility_cache = None;
    }

    pub(crate) fn with_visibility<R>(&mut self, operation: impl FnOnce(&mut Self) -> R) -> R {
        if self.visibility_cache.is_some() {
            return operation(self);
        }
        struct Batch<'a>(&'a mut FormState);
        impl Drop for Batch<'_> {
            fn drop(&mut self) {
                self.0.end_visibility_batch();
            }
        }
        self.begin_visibility_batch();
        let batch = Batch(self);
        operation(batch.0)
    }

    pub(super) fn invalidate_visibility(&mut self) {
        if let Some(cache) = &mut self.visibility_cache {
            cache.take();
        }
    }

    pub fn field_is_visible(&self, field: &FieldState) -> bool {
        Visibility::new(self).field(field)
    }

    pub fn section_is_visible(&self, section: &SectionState) -> bool {
        Visibility::new(self).path(&section.path)
    }

    pub fn visible_field_indices(&self) -> Vec<usize> {
        let visibility = Visibility::new(self);
        self.active_root()
            .and_then(|root| root.sections.get(self.section_index()))
            .filter(|section| visibility.path(&section.path))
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
