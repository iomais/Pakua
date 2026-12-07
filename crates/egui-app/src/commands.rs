//! Program A's command surface, mirrored.
//!
//! A drives its UI from Slint callbacks declared in `app.slint` and handled in
//! `crates/app/src/main.rs`. This module names the same commands, so the
//! toolbar and menus here can dispatch the thing A would dispatch, and the
//! report can say plainly which of them need A's engine behind them.
//!
//! `callback()` returns the name of A's callback exactly as it is written in
//! `crates/app/src/main.rs` (`on_add_url` -> `add_url`), so the mapping is
//! checkable line by line.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    AddUrl,
    AddTorrent,
    AddToBrowser,
    Resume,
    Stop,
    StopAll,
    Delete,
    DeleteCompleted,
    Options,
    Scheduler,
    StartQueue,
    StopQueue,
    AddBatch,
    AddCategory,
    DeleteCategory,
    CategoryProps,
    OpenDownloadFolder,
    OpenFile,
    Find,
    FindNext,
    ExportList,
    ImportList,
    Playlist,
    Grabber,
    OpenLimiter,
    CheckUpdate,
    About,
    Quit,
}

impl Cmd {
    /// A's callback name, without the `on_` prefix.
    pub fn callback(self) -> &'static str {
        match self {
            Cmd::AddUrl => "add_url",
            Cmd::AddTorrent => "add_torrent",
            Cmd::AddToBrowser => "add_to_browser",
            Cmd::Resume => "resume",
            Cmd::Stop => "cancel_download",
            Cmd::StopAll => "stop_all",
            Cmd::Delete => "delete",
            Cmd::DeleteCompleted => "delete_completed",
            Cmd::Options => "open_settings",
            Cmd::Scheduler => "open_scheduler",
            Cmd::StartQueue => "start_queue",
            Cmd::StopQueue => "stop_queue",
            Cmd::AddBatch => "add_batch",
            Cmd::AddCategory => "add_category",
            Cmd::DeleteCategory => "delete_category",
            Cmd::CategoryProps => "category_props",
            Cmd::OpenDownloadFolder => "open_download_folder",
            Cmd::OpenFile => "open_file",
            Cmd::Find => "find",
            Cmd::FindNext => "find_next",
            Cmd::ExportList => "export_list",
            Cmd::ImportList => "import_list",
            Cmd::Playlist => "playlist",
            Cmd::Grabber => "grabber",
            Cmd::OpenLimiter => "open_limiter",
            Cmd::CheckUpdate => "check_app_update",
            Cmd::About => "about",
            Cmd::Quit => "quit",
        }
    }

    /// True when A answers the command through `Manager` (the engine): it
    /// needs the download queue, a live connection, or the filesystem. Those
    /// cannot do anything in this slice, because the engine crate is not
    /// linked yet (see README).
    pub fn needs_engine(self) -> bool {
        matches!(
            self,
            Cmd::AddTorrent
                | Cmd::Resume
                | Cmd::Stop
                | Cmd::StopAll
                | Cmd::Delete
                | Cmd::DeleteCompleted
                | Cmd::StartQueue
                | Cmd::StopQueue
                | Cmd::AddBatch
                | Cmd::AddCategory
                | Cmd::DeleteCategory
                | Cmd::CategoryProps
                | Cmd::OpenDownloadFolder
                | Cmd::OpenFile
                | Cmd::Find
                | Cmd::FindNext
                | Cmd::ExportList
                | Cmd::ImportList
                | Cmd::Playlist
                | Cmd::Grabber
                | Cmd::OpenLimiter
                | Cmd::CheckUpdate
        )
    }

    /// What this slice can do with the command right now.
    pub fn state(self) -> &'static str {
        if self.needs_engine() {
            "needs A's engine"
        } else {
            "handled here"
        }
    }
}
