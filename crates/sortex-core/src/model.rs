//! The page model of a splitting session.
//!
//! All loaded stack PDFs form one continuous sequence of pages. Every page
//! has a category; documents are derived from the sequence:
//!
//! * `First` starts a new document and carries date and keywords,
//! * `Follow` and `Undefined` pages belong to the preceding first page,
//! * `Delete` pages are dropped on export.
//!
//! The first page that is not deleted is always a first page; the model
//! enforces this after every edit ([`Project::normalize`]).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    #[default]
    Undefined,
    First,
    Follow,
    Delete,
}

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Category::Undefined => "undefined",
            Category::First => "first",
            Category::Follow => "follow",
            Category::Delete => "delete",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "undefined" => Category::Undefined,
            "first" => Category::First,
            "follow" => Category::Follow,
            "delete" => Category::Delete,
            _ => return None,
        })
    }
}

/// One loaded stack PDF.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub path: PathBuf,
    pub page_count: u32,
    /// Scan date, from the PDF metadata or entered by the user.
    pub scan_date: Option<NaiveDate>,
}

impl Source {
    pub fn file_name(&self) -> String {
        self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }
}

/// State of one scanned page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    /// Index into [`Project::sources`].
    pub source: usize,
    /// 0-based page index inside the source PDF.
    pub page: u32,
    pub category: Category,
    /// Rotation chosen by the user, clockwise, 0/90/180/270.
    #[serde(default)]
    pub rotation: u16,
    #[serde(default)]
    pub date: Option<NaiveDate>,
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Result of the blank page detection (informational).
    #[serde(default)]
    pub blank_detected: bool,
    /// Rotation proposed by the orientation detection, not yet accepted.
    #[serde(default)]
    pub suggested_rotation: Option<u16>,
    /// The user moved this page by hand (see [`Project::moved_rows`]).
    #[serde(default)]
    pub moved: bool,
}

impl Page {
    pub fn new(source: usize, page: u32) -> Self {
        Page {
            source,
            page,
            category: Category::Undefined,
            rotation: 0,
            date: None,
            keywords: Vec::new(),
            blank_detected: false,
            suggested_rotation: None,
            moved: false,
        }
    }
}

/// A document as it will be exported.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentPlan {
    /// Row of the first page.
    pub first_row: usize,
    /// Rows of all pages that go into the document (deleted pages excluded).
    pub rows: Vec<usize>,
    pub date: Option<NaiveDate>,
    pub keywords: Vec<String>,
}

impl DocumentPlan {
    pub fn is_complete(&self) -> bool {
        self.date.is_some() && !self.keywords.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Issue {
    /// A first page without date or keywords.
    IncompleteFirstPage { row: usize },
    /// A source without scan date (needed for the page stamp).
    MissingScanDate { source: usize },
    /// Nothing to export.
    NoDocuments,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub sources: Vec<Source>,
    pub pages: Vec<Page>,
    #[serde(skip)]
    undo: Vec<Change>,
    #[serde(skip)]
    redo: Vec<Change>,
}

/// One undo step: the previous state of the pages it touched, or the whole
/// project when the sequence itself changed.
#[derive(Debug, Clone, PartialEq)]
enum Change {
    Pages(Vec<(usize, Page)>),
    Whole { sources: Vec<Source>, pages: Vec<Page> },
}

impl Project {
    pub fn new(sources: Vec<Source>) -> Self {
        let mut pages = Vec::new();
        for (si, s) in sources.iter().enumerate() {
            for p in 0..s.page_count {
                pages.push(Page::new(si, p));
            }
        }
        let mut project = Project { sources, pages, undo: vec![], redo: vec![] };
        project.normalize();
        project
    }

    /// Build a project from stored state (no undo history).
    pub fn from_parts(sources: Vec<Source>, pages: Vec<Page>) -> Self {
        let mut project = Project { sources, pages, undo: vec![], redo: vec![] };
        project.normalize();
        project
    }

    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }

    /// Original running number of a page over all stacks (1-based), as it is
    /// printed in the page stamp: the position in the paper stack, which does
    /// not change when single pages are moved.
    pub fn original_number(&self, row: usize) -> usize {
        let page = &self.pages[row];
        let before: usize = self.sources.iter().take(page.source).map(|s| s.page_count as usize).sum();
        before + page.page as usize + 1
    }

    /// The first page that is not deleted must be a first page.
    pub fn normalize(&mut self) {
        if let Some(p) = self.pages.iter_mut().find(|p| p.category != Category::Delete) {
            p.category = Category::First;
        }
    }

    /// Category as it will be used for export (undefined → follow).
    pub fn effective_category(&self, row: usize) -> Category {
        match self.pages[row].category {
            Category::Undefined => Category::Follow,
            c => c,
        }
    }

    /// The row of the first page a page belongs to.
    pub fn owner_of(&self, row: usize) -> Option<usize> {
        (0..=row).rev().find(|&r| self.pages[r].category == Category::First)
    }

    pub fn documents(&self) -> Vec<DocumentPlan> {
        let mut docs: Vec<DocumentPlan> = Vec::new();
        for (row, page) in self.pages.iter().enumerate() {
            match page.category {
                Category::Delete => {}
                Category::First => docs.push(DocumentPlan {
                    first_row: row,
                    rows: vec![row],
                    date: page.date,
                    keywords: page.keywords.clone(),
                }),
                Category::Follow | Category::Undefined => {
                    if let Some(doc) = docs.last_mut() {
                        doc.rows.push(row);
                    }
                }
            }
        }
        docs
    }

    pub fn issues(&self) -> Vec<Issue> {
        let mut issues = Vec::new();
        let docs = self.documents();
        if docs.is_empty() {
            issues.push(Issue::NoDocuments);
        }
        for doc in &docs {
            if !doc.is_complete() {
                issues.push(Issue::IncompleteFirstPage { row: doc.first_row });
            }
        }
        for (i, s) in self.sources.iter().enumerate() {
            if s.scan_date.is_none() {
                issues.push(Issue::MissingScanDate { source: i });
            }
        }
        issues
    }

    pub fn can_export(&self) -> bool {
        self.issues().is_empty()
    }

    pub fn first_incomplete_row(&self, from: usize) -> Option<usize> {
        let rows: Vec<usize> = self
            .documents()
            .into_iter()
            .filter(|d| !d.is_complete())
            .map(|d| d.first_row)
            .collect();
        rows.iter().copied().find(|&r| r > from).or_else(|| rows.first().copied())
    }

    /// Next row in direction `dir` (+1/-1). With `skip_deleted` rows of the
    /// category `Delete` are jumped over. Stays put at the ends.
    pub fn step(&self, from: usize, dir: i32, skip_deleted: bool) -> usize {
        let n = self.pages.len() as i64;
        if n == 0 {
            return 0;
        }
        let mut r = from as i64;
        loop {
            r += dir as i64;
            if r < 0 || r >= n {
                return from;
            }
            if !skip_deleted || self.pages[r as usize].category != Category::Delete {
                return r as usize;
            }
        }
    }

    // ---------------------------------------------------------------- edits

    fn record<F: FnOnce(&mut Project)>(&mut self, f: F) -> bool {
        let before_pages = self.pages.clone();
        let before_sources = self.sources.clone();
        f(self);
        self.normalize();
        let change = if before_pages.len() != self.pages.len()
            || before_sources != self.sources
            || before_pages.iter().zip(&self.pages).any(|(a, b)| a.source != b.source || a.page != b.page)
        {
            Change::Whole { sources: before_sources, pages: before_pages }
        } else {
            let diff: Vec<(usize, Page)> = before_pages
                .into_iter()
                .enumerate()
                .filter(|(i, p)| *p != self.pages[*i])
                .collect();
            if diff.is_empty() {
                return false;
            }
            Change::Pages(diff)
        };
        self.undo.push(change);
        self.redo.clear();
        true
    }

    fn apply_change(&mut self, change: Change) -> Change {
        match change {
            Change::Pages(list) => {
                let mut inverse = Vec::with_capacity(list.len());
                for (i, p) in list {
                    inverse.push((i, std::mem::replace(&mut self.pages[i], p)));
                }
                Change::Pages(inverse)
            }
            Change::Whole { sources, pages } => Change::Whole {
                sources: std::mem::replace(&mut self.sources, sources),
                pages: std::mem::replace(&mut self.pages, pages),
            },
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some(c) = self.undo.pop() else { return false };
        let inv = self.apply_change(c);
        self.redo.push(inv);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(c) = self.redo.pop() else { return false };
        let inv = self.apply_change(c);
        self.undo.push(inv);
        true
    }

    pub fn set_category(&mut self, rows: &[usize], cat: Category) -> bool {
        self.record(|p| {
            for &r in rows {
                if let Some(page) = p.pages.get_mut(r) {
                    page.category = cat;
                }
            }
            if cat == Category::First {
                for &r in rows {
                    p.fill_follow_gap(r);
                }
            }
        })
    }

    /// Pages without status directly above a new first page become follow
    /// pages of the preceding first page. Deleted pages are skipped; the walk
    /// stops at the next page that already has a first or follow status.
    fn fill_follow_gap(&mut self, row: usize) {
        if row == 0 || row >= self.pages.len() || self.owner_of(row - 1).is_none() {
            return;
        }
        for r in (0..row).rev() {
            match self.pages[r].category {
                Category::Undefined => self.pages[r].category = Category::Follow,
                Category::Delete => {}
                Category::First | Category::Follow => break,
            }
        }
    }

    pub fn rotate(&mut self, rows: &[usize], delta: i32) -> bool {
        self.record(|p| {
            for &r in rows {
                if let Some(page) = p.pages.get_mut(r) {
                    page.rotation = ((page.rotation as i32 + delta).rem_euclid(360)) as u16;
                    page.suggested_rotation = None;
                }
            }
        })
    }

    /// Accept the suggested rotation of the given rows.
    pub fn accept_rotation(&mut self, rows: &[usize]) -> bool {
        self.record(|p| {
            for &r in rows {
                if let Some(page) = p.pages.get_mut(r) {
                    if let Some(s) = page.suggested_rotation.take() {
                        page.rotation = s;
                    }
                }
            }
        })
    }

    pub fn rows_with_rotation_suggestion(&self) -> Vec<usize> {
        (0..self.pages.len()).filter(|&r| self.pages[r].suggested_rotation.is_some()).collect()
    }

    /// Set the date on the given rows (only first pages are touched).
    pub fn set_date(&mut self, rows: &[usize], date: Option<NaiveDate>) -> bool {
        self.record(|p| {
            for &r in rows {
                if let Some(page) = p.pages.get_mut(r) {
                    if page.category == Category::First {
                        page.date = date;
                    }
                }
            }
        })
    }

    /// Set the keywords on the given rows (only first pages are touched).
    pub fn set_keywords(&mut self, rows: &[usize], keywords: &[String]) -> bool {
        self.record(|p| {
            for &r in rows {
                if let Some(page) = p.pages.get_mut(r) {
                    if page.category == Category::First {
                        page.keywords = keywords.to_vec();
                    }
                }
            }
        })
    }

    pub fn set_scan_date(&mut self, source: usize, date: Option<NaiveDate>) -> bool {
        self.record(|p| {
            if let Some(s) = p.sources.get_mut(source) {
                s.scan_date = date;
            }
        })
    }

    /// Move a source (and all its pages) one position up (-1) or down (+1).
    pub fn move_source(&mut self, source: usize, dir: i32) -> bool {
        let target = source as i64 + dir as i64;
        if target < 0 || target as usize >= self.sources.len() {
            return false;
        }
        let target = target as usize;
        self.record(|p| {
            p.sources.swap(source, target);
            for page in &mut p.pages {
                if page.source == source {
                    page.source = target;
                } else if page.source == target {
                    page.source = source;
                }
            }
            // stable: pages moved by hand keep their order inside the stack
            p.pages.sort_by_key(|pg| pg.source);
        })
    }

    /// Move a source (and all its pages) so that it ends up at position
    /// `target` in the stack order. Pages keep their order inside a stack.
    pub fn move_source_to(&mut self, source: usize, target: usize) -> bool {
        let n = self.sources.len();
        if source >= n || n == 0 {
            return false;
        }
        let target = target.min(n - 1);
        if target == source {
            return false;
        }
        self.record(|p| {
            // order[new] = old
            let mut order: Vec<usize> = (0..n).collect();
            let s = order.remove(source);
            order.insert(target, s);
            let mut new_of = vec![0; n];
            for (new, &old) in order.iter().enumerate() {
                new_of[old] = new;
            }
            let old_sources = std::mem::take(&mut p.sources);
            let mut slots: Vec<Option<Source>> = old_sources.into_iter().map(Some).collect();
            p.sources = order.iter().map(|&old| slots[old].take().unwrap()).collect();
            for page in &mut p.pages {
                page.source = new_of[page.source];
            }
            p.pages.sort_by_key(|pg| pg.source);
        })
    }

    /// Append further stacks at the end. Sources whose path is already
    /// loaded are skipped. Returns the indices of the added sources.
    pub fn add_sources(&mut self, sources: Vec<Source>) -> Vec<usize> {
        let new: Vec<Source> = sources
            .into_iter()
            .filter(|s| !self.sources.iter().any(|o| o.path == s.path))
            .fold(Vec::new(), |mut acc, s| {
                if !acc.iter().any(|o: &Source| o.path == s.path) {
                    acc.push(s);
                }
                acc
            });
        if new.is_empty() {
            return vec![];
        }
        let start = self.sources.len();
        self.record(|p| {
            for (i, s) in new.into_iter().enumerate() {
                for page in 0..s.page_count {
                    p.pages.push(Page::new(start + i, page));
                }
                p.sources.push(s);
            }
            p.normalize();
        });
        (start..self.sources.len()).collect()
    }

    /// Move the given rows one position up (-1) or down (+1) as a block.
    /// Returns the new rows of the moved pages (empty if nothing moved).
    pub fn move_rows(&mut self, rows: &[usize], dir: i32) -> Vec<usize> {
        let n = self.pages.len();
        let mut sel: Vec<usize> = rows.iter().copied().filter(|&r| r < n).collect();
        sel.sort_unstable();
        sel.dedup();
        if sel.is_empty() || dir == 0 {
            return vec![];
        }
        let target = if dir < 0 {
            if sel[0] == 0 {
                return vec![];
            }
            sel[0] - 1
        } else {
            let last = *sel.last().unwrap();
            if last + 1 >= n {
                return vec![];
            }
            // insert before the row after the next unselected one
            last + 2 - sel.len()
        };
        self.move_rows_to(&sel, target)
    }

    /// Move the given rows as a block so that the first of them ends up at
    /// position `target` (counted after removing them). Returns the new rows.
    pub fn move_rows_to(&mut self, rows: &[usize], target: usize) -> Vec<usize> {
        let n = self.pages.len();
        let mut sel: Vec<usize> = rows.iter().copied().filter(|&r| r < n).collect();
        sel.sort_unstable();
        sel.dedup();
        if sel.is_empty() {
            return vec![];
        }
        let target = target.min(n - sel.len());
        let new_rows: Vec<usize> = (target..target + sel.len()).collect();
        if new_rows == sel {
            return vec![];
        }
        self.record(|p| {
            let mut moved = Vec::with_capacity(sel.len());
            for &r in sel.iter().rev() {
                moved.push(p.pages.remove(r));
            }
            moved.reverse();
            for (i, mut page) in moved.into_iter().enumerate() {
                page.moved = true;
                p.pages.insert(target + i, page);
            }
        });
        new_rows
    }

    /// True when pages are no longer in the order of the paper stacks.
    pub fn is_reordered(&self) -> bool {
        self.pages.windows(2).any(|w| (w[0].source, w[0].page) > (w[1].source, w[1].page))
    }

    /// Which rows are no longer at their place in the paper stack.
    ///
    /// The pages that count as unmoved are the largest set of pages that are
    /// still in stack order (a longest increasing subsequence of the stamp
    /// numbers); every other page counts as moved. So moving one page marks
    /// only that page, not the pages it jumped over. Where several such sets
    /// exist, the pages the user moved by hand are the ones marked.
    pub fn moved_rows(&self) -> Vec<bool> {
        let n = self.pages.len();
        if !self.is_reordered() {
            return vec![false; n];
        }
        // Best chain ending at a row: (kept pages, kept pages not moved by hand).
        // Fenwick tree over the stamp numbers holds the best chain so far.
        type Chain = ((usize, usize), Option<usize>);
        let total = self.sources.iter().map(|s| s.page_count as usize).sum::<usize>().max(n);
        let mut tree: Vec<Chain> = vec![((0, 0), None); total + 1];
        let mut prev: Vec<Option<usize>> = vec![None; n];
        let mut best_end: Chain = ((0, 0), None);
        for row in 0..n {
            let num = self.original_number(row);
            // best chain over smaller stamp numbers
            let mut q = ((0, 0), None);
            let mut i = num - 1;
            while i > 0 {
                if tree[i].0 > q.0 {
                    q = tree[i];
                }
                i &= i - 1;
            }
            prev[row] = q.1;
            let val = ((q.0 .0 + 1, q.0 .1 + usize::from(!self.pages[row].moved)), Some(row));
            if val.0 > best_end.0 {
                best_end = val;
            }
            let mut i = num;
            while i <= total {
                if val.0 > tree[i].0 {
                    tree[i] = val;
                }
                i += i & i.wrapping_neg();
            }
        }
        let mut moved = vec![true; n];
        let mut cur = best_end.1;
        while let Some(r) = cur {
            moved[r] = false;
            cur = prev[r];
        }
        moved
    }

    /// Apply detection results without creating an undo step.
    pub fn apply_detection(&mut self, row: usize, blank: bool, suggested_rotation: Option<u16>) {
        if let Some(page) = self.pages.get_mut(row) {
            page.blank_detected = blank;
            if blank && page.category == Category::Undefined {
                page.category = Category::Delete;
            }
            page.suggested_rotation = suggested_rotation.filter(|r| *r != page.rotation);
        }
        self.normalize();
    }

    /// Clear undo history (after loading).
    pub fn reset_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(counts: &[u32]) -> Project {
        Project::new(
            counts
                .iter()
                .enumerate()
                .map(|(i, &c)| Source {
                    path: format!("/s/{i}.pdf").into(),
                    page_count: c,
                    scan_date: Some(NaiveDate::from_ymd_opt(2026, 12, 5).unwrap()),
                })
                .collect(),
        )
    }

    fn d() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 2).unwrap()
    }

    #[test]
    fn first_page_is_forced() {
        let mut p = project(&[4]);
        assert_eq!(p.pages[0].category, Category::First);
        p.set_category(&[0], Category::Follow);
        assert_eq!(p.pages[0].category, Category::First);
        p.set_category(&[0], Category::Delete);
        assert_eq!(p.pages[0].category, Category::Delete);
        assert_eq!(p.pages[1].category, Category::First);
    }

    #[test]
    fn new_first_page_fills_gap_with_follow_pages() {
        let mut p = project(&[6]);
        p.set_category(&[2], Category::Delete);
        p.set_category(&[4], Category::First);
        let cats: Vec<Category> = p.pages.iter().map(|pg| pg.category).collect();
        use Category::*;
        assert_eq!(cats, vec![First, Follow, Delete, Follow, First, Undefined]);
        // The walk stops at the preceding first page.
        p.set_category(&[1], Category::Undefined);
        p.set_category(&[5], Category::First);
        assert_eq!(p.pages[1].category, Undefined);
        // Gap filling is part of the same undo step.
        p.set_category(&[3], Category::Undefined);
        p.set_category(&[4], Category::Undefined);
        p.set_category(&[5], Category::Follow);
        p.set_category(&[5], Category::First);
        assert_eq!(p.pages[3].category, Follow);
        p.undo();
        assert_eq!(p.pages[3].category, Undefined);
        assert_eq!(p.pages[5].category, Follow);
    }

    #[test]
    fn documents_span_stacks_and_skip_deleted() {
        let mut p = project(&[3, 3]);
        p.set_category(&[1], Category::Delete);
        p.set_category(&[4], Category::First);
        let docs = p.documents();
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0].rows, vec![0, 2, 3]);
        assert_eq!(docs[1].rows, vec![4, 5]);
    }

    #[test]
    fn export_requires_complete_first_pages() {
        let mut p = project(&[2]);
        assert!(!p.can_export());
        p.set_date(&[0], Some(d()));
        assert!(!p.can_export());
        p.set_keywords(&[0], &["Rechnung".into()]);
        assert!(p.can_export());
        p.set_category(&[1], Category::First);
        assert_eq!(p.first_incomplete_row(0), Some(1));
        p.sources[0].scan_date = None;
        assert!(p.issues().contains(&Issue::MissingScanDate { source: 0 }));
    }

    #[test]
    fn date_only_on_first_pages() {
        let mut p = project(&[2]);
        p.set_date(&[0, 1], Some(d()));
        assert_eq!(p.pages[0].date, Some(d()));
        assert_eq!(p.pages[1].date, None);
    }

    #[test]
    fn undo_redo() {
        let mut p = project(&[3]);
        p.set_category(&[2], Category::First);
        p.rotate(&[1], 90);
        p.rotate(&[1], 90);
        assert_eq!(p.pages[1].rotation, 180);
        assert!(p.undo());
        assert_eq!(p.pages[1].rotation, 90);
        assert!(p.undo());
        assert!(p.undo());
        assert_eq!(p.pages[2].category, Category::Undefined);
        assert!(!p.undo());
        assert!(p.redo());
        assert_eq!(p.pages[2].category, Category::First);
        p.set_category(&[1], Category::Delete);
        assert!(!p.can_redo());
    }

    #[test]
    fn noop_edit_creates_no_step() {
        let mut p = project(&[2]);
        assert!(!p.set_category(&[0], Category::First));
        assert!(!p.can_undo());
    }

    #[test]
    fn navigation_skips_deleted() {
        let mut p = project(&[5]);
        p.set_category(&[1, 2], Category::Delete);
        assert_eq!(p.step(0, 1, true), 3);
        assert_eq!(p.step(0, 1, false), 1);
        assert_eq!(p.step(3, -1, true), 0);
        assert_eq!(p.step(4, 1, true), 4);
    }

    #[test]
    fn move_source_reorders_and_undoes() {
        let mut p = project(&[2, 1]);
        p.rotate(&[2], 90);
        assert!(p.move_source(1, -1));
        assert_eq!(p.pages[0].source, 0);
        assert_eq!(p.sources[0].path, PathBuf::from("/s/1.pdf"));
        assert_eq!(p.pages[0].rotation, 90);
        assert_eq!(p.pages[0].category, Category::First);
        assert!(p.undo());
        assert_eq!(p.sources[0].path, PathBuf::from("/s/0.pdf"));
    }

    #[test]
    fn detection_marks_blank_pages() {
        let mut p = project(&[3]);
        p.apply_detection(1, true, None);
        p.apply_detection(2, false, Some(180));
        assert_eq!(p.pages[1].category, Category::Delete);
        assert_eq!(p.pages[2].suggested_rotation, Some(180));
        p.accept_rotation(&[2]);
        assert_eq!(p.pages[2].rotation, 180);
        assert!(!p.can_undo() || p.undo());
        assert_eq!(p.pages[2].rotation, 0);
    }

    #[test]
    fn move_rows_keeps_stamp_numbers() {
        let mut p = project(&[3, 2]);
        assert_eq!(p.move_rows(&[3], -1), vec![2]);
        let order: Vec<(usize, u32)> = p.pages.iter().map(|pg| (pg.source, pg.page)).collect();
        assert_eq!(order, vec![(0, 0), (0, 1), (1, 0), (0, 2), (1, 1)]);
        assert_eq!(p.original_number(2), 4);
        assert_eq!(p.original_number(3), 3);
        assert!(p.is_reordered());
        assert!(p.undo());
        assert!(!p.is_reordered());
    }

    #[test]
    fn moved_rows_marks_only_the_moved_pages() {
        let mut p = project(&[6]);
        assert!(p.moved_rows().iter().all(|m| !m));
        // page 5 (row 4) to the front of page 2
        assert_eq!(p.move_rows_to(&[4], 1), vec![1]);
        assert_eq!(p.moved_rows(), vec![false, true, false, false, false, false]);
        assert_eq!(p.original_number(1), 5);
        // a block of two pages to the end
        p.move_rows_to(&[2, 3], 4);
        let order: Vec<u32> = p.pages.iter().map(|pg| pg.page).collect();
        assert_eq!(order, vec![0, 4, 3, 5, 1, 2]);
        assert_eq!(p.moved_rows(), vec![false, true, false, false, true, true]);
        assert!(p.undo());
        assert!(p.undo());
        assert!(p.moved_rows().iter().all(|m| !m));
    }

    #[test]
    fn move_rows_block_and_bounds() {
        let mut p = project(&[5]);
        assert!(p.move_rows(&[0], -1).is_empty());
        assert!(p.move_rows(&[4], 1).is_empty());
        assert_eq!(p.move_rows(&[1, 2], 1), vec![2, 3]);
        let order: Vec<u32> = p.pages.iter().map(|pg| pg.page).collect();
        assert_eq!(order, vec![0, 3, 1, 2, 4]);
        assert_eq!(p.move_rows_to(&[4], 0), vec![0]);
        let order: Vec<u32> = p.pages.iter().map(|pg| pg.page).collect();
        assert_eq!(order, vec![4, 0, 3, 1, 2]);
        // the first page that is not deleted is a first page again
        assert_eq!(p.pages[0].category, Category::First);
    }

    #[test]
    fn move_source_keeps_manual_order() {
        let mut p = project(&[2, 2]);
        p.move_rows(&[1], -1);
        p.move_source(0, 1);
        let order: Vec<(usize, u32)> = p.pages.iter().map(|pg| (pg.source, pg.page)).collect();
        assert_eq!(order, vec![(0, 0), (0, 1), (1, 1), (1, 0)]);
    }

    #[test]
    fn move_source_to_any_position() {
        let mut p = project(&[1, 2, 1]);
        p.rotate(&[1], 90);
        assert!(p.move_source_to(0, 2));
        let names: Vec<String> = p.sources.iter().map(|s| s.file_name()).collect();
        assert_eq!(names, vec!["1.pdf", "2.pdf", "0.pdf"]);
        let order: Vec<(usize, u32)> = p.pages.iter().map(|pg| (pg.source, pg.page)).collect();
        assert_eq!(order, vec![(0, 0), (0, 1), (1, 0), (2, 0)]);
        assert_eq!(p.pages[0].rotation, 90);
        assert!(!p.move_source_to(1, 1));
        assert!(p.move_source_to(2, 0));
        let names: Vec<String> = p.sources.iter().map(|s| s.file_name()).collect();
        assert_eq!(names, vec!["0.pdf", "1.pdf", "2.pdf"]);
        assert!(p.undo());
        assert_eq!(p.sources[0].file_name(), "1.pdf");
    }

    #[test]
    fn add_sources_appends_and_skips_known() {
        let mut p = project(&[2]);
        p.set_category(&[1], Category::Delete);
        let extra = |name: &str, n: u32| Source { path: name.into(), page_count: n, scan_date: None };
        let added = p.add_sources(vec![extra("/s/0.pdf", 2), extra("/t/a.pdf", 3), extra("/t/a.pdf", 3)]);
        assert_eq!(added, vec![1]);
        assert_eq!(p.sources.len(), 2);
        assert_eq!(p.pages.len(), 5);
        assert_eq!(p.pages[1].category, Category::Delete);
        assert_eq!((p.pages[4].source, p.pages[4].page), (1, 2));
        assert_eq!(p.original_number(4), 5);
        assert!(p.add_sources(vec![extra("/t/a.pdf", 3)]).is_empty());
        assert!(p.undo());
        assert_eq!(p.pages.len(), 2);
        assert_eq!(p.sources.len(), 1);
    }
}
