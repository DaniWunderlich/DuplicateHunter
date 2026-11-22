use crate::{index::add, *};
use dh_treemap::WeightedItem;
use std::{cmp::Ordering, collections::BTreeSet};

pub struct AnalysisSession {
    index: ScanIndex,
    navigation: NavigationState,
    query: DuplicateQuery,
}

impl AnalysisSession {
    pub fn new(index: ScanIndex) -> Self {
        Self {
            index,
            navigation: NavigationState::default(),
            query: DuplicateQuery::default(),
        }
    }
    pub fn index(&self) -> &ScanIndex {
        &self.index
    }
    pub fn navigation(&self) -> &NavigationState {
        &self.navigation
    }
    pub fn query(&self) -> &DuplicateQuery {
        &self.query
    }

    pub fn set_query(&mut self, mut query: DuplicateQuery) -> Result<(), AnalysisError> {
        query.extension = query
            .extension
            .map(|e| e.trim().trim_start_matches('.').to_lowercase());
        if query
            .extension
            .as_ref()
            .is_some_and(|e| e.contains(['/', '\\', '\0']))
        {
            return Err(AnalysisError::InvalidFilter);
        }
        self.query = query;
        if self.navigation.view == ViewKind::Duplicates
            && self
                .navigation
                .selected_group_id
                .is_some_and(|id| !self.group_matches(id))
        {
            self.navigation.selected_group_id = None;
            self.navigation.selected_file_id = None;
        }
        Ok(())
    }

    /// Validate first, then commit the complete next navigation state.
    pub fn navigate(&mut self, action: NavigationAction) -> Result<(), AnalysisError> {
        let mut next = self.navigation.clone();
        let show_duplicates = matches!(&action, NavigationAction::ShowDuplicates { .. });
        match action {
            NavigationAction::SwitchView { view } => {
                next.view = view;
                if view == ViewKind::Duplicates
                    && next
                        .selected_group_id
                        .is_some_and(|id| !self.group_matches(id))
                {
                    next.selected_group_id = None;
                    next.selected_file_id = None;
                }
            }
            NavigationAction::OpenDirectory { id }
            | NavigationAction::ShowDuplicates { directory_id: id } => {
                self.index.require_directory(&id)?;
                let view = if show_duplicates {
                    ViewKind::Duplicates
                } else {
                    ViewKind::Treemap
                };
                next = NavigationState {
                    directory_id: id,
                    view,
                    ..NavigationState::default()
                };
            }
            NavigationAction::Up => {
                if next.other_members.take().is_none() {
                    next.directory_id = self.index.nodes[&next.directory_id]
                        .parent_id
                        .clone()
                        .unwrap_or_else(|| ROOT_ID.into());
                }
                next.selected_file_id = None;
                next.selected_group_id = None;
                next.view = ViewKind::Treemap;
            }
            NavigationAction::RevealFile { file_id } => {
                let node = self
                    .index
                    .file_node(file_id)
                    .ok_or(AnalysisError::UnknownFile)?;
                next = NavigationState {
                    directory_id: node.parent_id.clone().expect("file parent"),
                    selected_file_id: Some(file_id),
                    selected_group_id: self.index.membership.get(&file_id).copied(),
                    view: ViewKind::Treemap,
                    other_members: None,
                };
            }
            NavigationAction::SelectGroup { group_id } => {
                let group = self
                    .index
                    .groups
                    .get(&group_id)
                    .ok_or(AnalysisError::UnknownGroup)?;
                if !group
                    .file_ids
                    .iter()
                    .any(|id| self.in_scope(*id) && self.file_matches(*id))
                {
                    let file_id = group
                        .file_ids
                        .iter()
                        .filter(|id| self.file_matches(**id))
                        .min()
                        .ok_or(AnalysisError::InvalidFilter)?;
                    let node = self.index.file_node(*file_id).expect("indexed file");
                    next.directory_id = node.parent_id.clone().expect("file parent");
                    next.other_members = None;
                }
                next.selected_group_id = Some(group_id);
                next.selected_file_id = None;
                next.view = ViewKind::Duplicates;
            }
            NavigationAction::OpenOther { member_ids } => {
                let children = &self.index.require_directory(&next.directory_id)?.children;
                let members: BTreeSet<_> = member_ids.iter().cloned().collect();
                if next.other_members.is_some()
                    || members.is_empty()
                    || members.len() != member_ids.len()
                    || !members.iter().all(|id| children.contains(id))
                {
                    return Err(AnalysisError::InvalidOther);
                }
                next.other_members = Some(members.into_iter().collect());
                next.selected_file_id = None;
                next.selected_group_id = None;
                next.view = ViewKind::Treemap;
            }
        }
        self.navigation = next;
        Ok(())
    }

    pub fn view(&self, options: ViewOptions) -> Result<AnalysisView, AnalysisError> {
        let directory = self
            .index
            .require_directory(&self.navigation.directory_id)?
            .clone();
        let ids = self
            .navigation
            .other_members
            .as_ref()
            .unwrap_or(&directory.children);
        let children: Vec<_> = ids.iter().map(|id| self.index.nodes[id].clone()).collect();
        let weighted: Vec<_> = children
            .iter()
            .map(|node| WeightedItem {
                id: node.id.clone(),
                weight: node.weight(options.mode),
                duplicate_ratio: node.duplicate_ratio(options.mode),
            })
            .collect();
        // Once inside Other, reveal its individual members rather than re-bucketing them.
        let mut layout_options = options.layout;
        if self.navigation.other_members.is_some() {
            layout_options.min_area = 0.0;
        }
        let layout = dh_treemap::layout(&weighted, layout_options)?;
        let mut scope = ScopeSummary::default();
        for child in &children {
            scope.total_size = add(scope.total_size, child.total_size)?;
            scope.file_count = add(scope.file_count, child.file_count)?;
            scope.duplicate_file_count =
                add(scope.duplicate_file_count, child.duplicate_file_count)?;
            scope.duplicate_bytes = add(scope.duplicate_bytes, child.duplicate_bytes)?;
        }
        let mut groups: Vec<_> = self
            .index
            .groups
            .values()
            .filter(|g| self.group_matches(g.id))
            .map(|group| {
                let mut files: Vec<_> = group
                    .file_ids
                    .iter()
                    .map(|id| FileLocation {
                        file: self.index.files[id].clone(),
                        in_scope: self.in_scope(*id),
                        matches_filter: self.in_scope(*id) && self.file_matches(*id),
                    })
                    .collect();
                files.sort_by(|a, b| {
                    a.file
                        .path
                        .encoding
                        .cmp(&b.file.path.encoding)
                        .then(a.file.path.raw.cmp(&b.file.path.raw))
                });
                let name = files
                    .iter()
                    .find(|f| f.matches_filter)
                    .expect("matching group member")
                    .file
                    .name
                    .display
                    .clone();
                GroupView {
                    group: group.clone(),
                    representative_name: name,
                    locations: files,
                }
            })
            .collect();
        groups.sort_by(|a, b| {
            let key = match self.query.sort {
                GroupSort::Size => ordered(a.group.size.cmp(&b.group.size), self.query.ascending),
                GroupSort::Copies => ordered(
                    a.group.copy_count.cmp(&b.group.copy_count),
                    self.query.ascending,
                ),
                GroupSort::Savings => {
                    match (a.group.potential_savings, b.group.potential_savings) {
                        (Some(a), Some(b)) => ordered(a.cmp(&b), self.query.ascending),
                        (Some(_), None) => Ordering::Less,
                        (None, Some(_)) => Ordering::Greater,
                        (None, None) => Ordering::Equal,
                    }
                }
            };
            key.then(a.group.id.cmp(&b.group.id))
        });
        let mut summary = DuplicateSummary {
            group_count: groups.len() as u64,
            savings_complete: self.index.savings_complete,
            ..DuplicateSummary::default()
        };
        for group in &groups {
            summary.location_count = add(summary.location_count, group.locations.len() as u64)?;
            summary.matching_location_count = add(
                summary.matching_location_count,
                group.locations.iter().filter(|f| f.matches_filter).count() as u64,
            )?;
            summary.duplicate_bytes = add(summary.duplicate_bytes, group.group.duplicate_bytes)?;
            if let Some(savings) = group.group.potential_savings {
                summary.known_potential_savings = add(summary.known_potential_savings, savings)?;
            } else {
                summary.savings_complete = false;
            }
        }
        let mut breadcrumbs = Vec::new();
        let mut cursor = Some(directory.id.clone());
        while let Some(id) = cursor {
            let node = &self.index.nodes[&id];
            breadcrumbs.push(Breadcrumb {
                id: id.clone(),
                label: node.label.clone(),
                is_other: false,
            });
            cursor = node.parent_id.clone();
        }
        breadcrumbs.reverse();
        if self.navigation.other_members.is_some() {
            breadcrumbs.push(Breadcrumb {
                id: "other".into(),
                label: "Other".into(),
                is_other: true,
            });
        }
        Ok(AnalysisView {
            schema_version: 1,
            scan_id: self.index.scan_id.clone(),
            scan_status: self.index.status,
            scan_errors: self.index.errors.clone(),
            navigation: self.navigation.clone(),
            selected_file: self
                .navigation
                .selected_file_id
                .and_then(|id| self.index.file(id).cloned()),
            query: self.query.clone(),
            mode: options.mode,
            breadcrumbs,
            directory,
            scope,
            children,
            duplicate_groups: groups,
            duplicate_summary: summary,
            layout,
        })
    }

    fn group_matches(&self, id: u64) -> bool {
        self.index.groups[&id]
            .file_ids
            .iter()
            .any(|id| self.in_scope(*id) && self.file_matches(*id))
    }
    fn in_scope(&self, file_id: u64) -> bool {
        self.in_state(&self.navigation, file_id)
    }
    fn in_state(&self, state: &NavigationState, file_id: u64) -> bool {
        match &state.other_members {
            Some(ids) => ids.iter().any(|id| self.index.contains_file(id, file_id)),
            None => self.index.contains_file(&state.directory_id, file_id),
        }
    }
    fn file_matches(&self, id: u64) -> bool {
        let file = &self.index.files[&id];
        if file.size < self.query.min_size
            || !file
                .path
                .display
                .to_lowercase()
                .contains(&self.query.search.to_lowercase())
        {
            return false;
        }
        if let Some(extension) = &self.query.extension {
            let path = file.path.to_path_buf().expect("validated native path");
            let actual = path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if &actual != extension {
                return false;
            }
        }
        true
    }
}

fn ordered(order: Ordering, ascending: bool) -> Ordering {
    if ascending { order } else { order.reverse() }
}
