//! The open page, "back" history and search (docs/pages.md §2, §4, §10).

use std::sync::Arc;

use musiq_core::api::{AlbumKey, ArtistKey};

use crate::index::{Found, GenreKey, Index};
use crate::state::{Page, State};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Detail {
    Album(AlbumKey),
    Artist(ArtistKey),
    Genre(GenreKey),
    Playlist(u32),
    MostPlayed,
    RecentlyPlayed,
}

/// Remembered state of one list.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ViewState {
    /// Index of the selected track in the list.
    pub selected: Option<usize>,
    /// The top row and how far it is scrolled (`Ui::top_row`).
    pub at: (usize, f32),
    /// `at` must be applied on the next frame.
    pub restore: bool,
    /// The selected row must be scrolled into view (keyboard).
    pub reveal: bool,
    /// "Show all" (§18).
    pub all_artists: bool,
    pub all_albums: bool,
}

impl ViewState {
    /// A new list starting at the top.
    fn fresh() -> Self {
        Self {
            restore: true,
            ..Self::default()
        }
    }

    fn returned(self) -> Self {
        Self {
            restore: true,
            reveal: false,
            ..self
        }
    }
}

/// A place to return to with "Back".
#[derive(Debug, Clone)]
pub struct Place {
    page: Page,
    detail: Option<Detail>,
    search: String,
    view: ViewState,
    results: ViewState,
}

impl State {
    /// Sidebar click: history and search are cleared.
    pub fn open_section(&mut self, page: Page) {
        self.page = page;
        self.detail = None;
        self.search.clear();
        self.history.clear();
        self.view = ViewState::fresh();
    }

    pub fn open_detail(&mut self, detail: Detail) {
        if self.search.is_empty() && self.detail.as_ref() == Some(&detail) {
            return;
        }
        let page = match detail {
            Detail::Album(_) => Page::Albums,
            Detail::Artist(_) => Page::Artists,
            Detail::Genre(_) => Page::Genres,
            Detail::Playlist(_) | Detail::MostPlayed | Detail::RecentlyPlayed => Page::Playlists,
        };
        self.history.push(Place {
            page: self.page,
            detail: self.detail.take(),
            search: std::mem::take(&mut self.search),
            view: self.view,
            results: self.results,
        });
        self.page = page;
        self.detail = Some(detail);
        self.view = ViewState::fresh();
    }

    /// A page not in the sidebar (Queue): "Back" keeps the place to return to.
    /// If already open, returns there.
    pub fn toggle_page(&mut self, page: Page) {
        if self.page == page && self.detail.is_none() && self.search.is_empty() {
            self.back();
            return;
        }
        self.history.push(Place {
            page: self.page,
            detail: self.detail.take(),
            search: std::mem::take(&mut self.search),
            view: self.view,
            results: self.results,
        });
        self.page = page;
        self.view = ViewState::fresh();
    }

    pub fn back(&mut self) {
        let Some(place) = self.history.pop() else {
            return;
        };
        self.page = place.page;
        self.detail = place.detail;
        self.view = place.view.returned();
        self.results = place.results.returned();
        // The search text is restored, and the results do not start from the top.
        self.query.clone_from(&place.search);
        self.search = place.search;
        // The table must not jump to the selected row.
        self.songs.keep_scroll = true;
    }

    /// If the search text changed, results start from the top and selection is cleared.
    pub fn sync_search(&mut self) {
        if self.query == self.search {
            return;
        }
        // If the text was cleared, the page underneath returns to its place.
        if self.search.is_empty() {
            self.view = self.view.returned();
            self.songs.keep_scroll = true;
        }
        self.query.clone_from(&self.search);
        self.results = ViewState::fresh();
    }

    pub fn index(&mut self) -> Option<Arc<Index>> {
        let library = self.library.as_ref()?;
        Some(
            self.index
                .get_or_insert_with(|| Arc::new(Index::new(library)))
                .clone(),
        )
    }

    /// Result for the current search text; cached while text and library are unchanged.
    pub fn found(&mut self) -> Option<Arc<Found>> {
        let index = self.index()?;
        match &self.found {
            Some((query, found)) if *query == self.search => Some(found.clone()),
            _ => {
                let found = Arc::new(index.search(&self.search));
                self.found = Some((self.search.clone(), found.clone()));
                Some(found)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn artist(name: &str) -> Detail {
        Detail::Artist(Some(name.into()))
    }

    #[test]
    fn back_returns_to_the_search_and_the_sidebar_forgets_it() {
        let mut state = State {
            page: Page::Songs,
            search: "ge".into(),
            ..State::default()
        };
        state.sync_search();
        state.results.selected = Some(3);
        state.open_detail(artist("Zaur"));
        assert_eq!(state.page, Page::Artists);
        assert!(state.search.is_empty());
        state.sync_search();
        state.open_detail(artist("Alice"));

        state.back();
        assert_eq!(state.detail, Some(artist("Zaur")));
        state.back();
        state.sync_search();
        assert_eq!((state.page, state.detail.as_ref()), (Page::Songs, None));
        assert_eq!(state.search, "ge");
        assert_eq!(state.results.selected, Some(3));

        state.open_detail(artist("Zaur"));
        state.open_section(Page::Home);
        state.back();
        assert_eq!((state.page, state.detail.as_ref()), (Page::Home, None));
    }
}
