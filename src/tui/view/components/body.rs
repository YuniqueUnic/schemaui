use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    widgets::{Block, Borders, Paragraph},
};

use crate::tui::state::FormState;

use super::{
    fields::render_fields,
    sections::{RootTabsView, SectionTabsView, render_root_tabs, render_section_tabs},
};

pub fn render_body(
    frame: &mut Frame<'_>,
    area: Rect,
    form_state: &mut FormState,
    enable_cursor: bool,
) {
    form_state.with_visibility(|form| draw_body(frame, area, form, enable_cursor));
}

fn draw_body(frame: &mut Frame<'_>, area: Rect, form_state: &mut FormState, enable_cursor: bool) {
    form_state.normalize_focus();
    if form_state.is_empty() {
        let placeholder = Paragraph::new("No editable fields in schema")
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(placeholder, area);
        return;
    }

    let root_tabs_view = build_root_tabs_view(form_state);
    let show_root_tabs = root_tabs_view
        .as_ref()
        .map(|view| view.titles.len() > 1)
        .unwrap_or(false);
    let section_tabs_view = build_section_tabs_view(form_state);
    let show_section_tabs = section_tabs_view
        .as_ref()
        .map(|view| view.titles.len() > 1)
        .unwrap_or(false);

    let mut constraints = Vec::new();
    if show_root_tabs {
        constraints.push(Constraint::Length(3));
    }
    if show_section_tabs {
        constraints.push(Constraint::Length(3));
    }
    constraints.push(Constraint::Min(1));

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    let mut index = 0;
    if show_root_tabs {
        if let Some(view) = root_tabs_view.as_ref() {
            render_root_tabs(frame, chunks[index], view);
        }
        index += 1;
    }
    if show_section_tabs {
        if let Some(view) = section_tabs_view.as_ref() {
            render_section_tabs(frame, chunks[index], view);
        }
        index += 1;
    }
    render_fields(frame, chunks[index], form_state, enable_cursor);
}

fn build_root_tabs_view(form_state: &FormState) -> Option<RootTabsView> {
    if form_state.roots.is_empty() {
        return None;
    }
    let visible = form_state.visible_root_indices();
    Some(RootTabsView {
        titles: visible
            .iter()
            .map(|index| form_state.roots[*index].title.clone())
            .collect(),
        selected: visible
            .iter()
            .position(|index| *index == form_state.root_index())
            .unwrap_or(0),
    })
}

fn build_section_tabs_view(form_state: &FormState) -> Option<SectionTabsView> {
    let root = form_state.active_root()?;
    let visible = form_state.visible_section_indices();
    Some(SectionTabsView {
        titles: visible
            .iter()
            .map(|index| {
                let section = &root.sections[*index];
                if section.depth == 0 {
                    section.title.clone()
                } else {
                    format!("{}{}", ">".repeat(section.depth), section.title)
                }
            })
            .collect(),
        selected: visible
            .iter()
            .position(|index| *index == form_state.section_index())
            .unwrap_or(0),
        label: format!("{} Sections", root.title),
    })
}
