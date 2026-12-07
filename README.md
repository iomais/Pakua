<div align="center">

# Pakua

A download manager for Windows, written in Rust.

</div>

---

## What it does

Pakua takes a link, splits the file across several connections, and writes it to
your disk. If the connection drops, it picks the file up where it stopped.

- Several connections per file, with the progress of each one drawn in the
  download window.
- Queues, so a long list of files runs in the order you want.
- A scheduler for downloads you want to start later.
- A browser add-in for Chrome, Edge and Brave: a link you click in the browser
  lands in Pakua instead of the browser's own downloader.
- Video pages: a page with a video is resolved into the qualities you can pick
  from, and the chosen one is downloaded and joined.
- Twelve settings pages: General, File types, Save to, Downloads, Connection,
  Proxy / Socks, Sites Logins, Accounts, Sounds, Regional, Archives, Remote.

## Install

Two ways, both from the [Releases](../../releases/latest) page:

- `PakuaSetup.exe` installs the program and the browser helper.
- `pakua.exe` runs without installing. Keep `pakua-host.exe` next to it if you
  want the browser add-in to work.

Windows 10 or 11, 64-bit.

## The browser add-in

1. Start Pakua.
2. Menu **Tasks**, then **Add to browser…**. That writes the add-in, copies its
   folder path and opens your browser's extensions page.
3. Turn on **Developer mode**, click **Load unpacked**, paste the path and pick
   the folder. In Chrome and Edge the folder is
   `%APPDATA%\Pakua\Pakua\data\extension`.
4. If the add-in asks for a permission the first time you use it, allow it.

After a program update, if the add-in stops answering, remove it from the
extensions page and load it again from the folder the new build reports.

## Where Pakua keeps its files

- Downloads and settings: `%APPDATA%\Pakua\Pakua\data`
- Diagnostic log: `pakua-diag.log` in the same folder

## Build from source

Needs a Windows machine with the Rust toolchain:

```
cargo build --release -p pakua --features engine --bins
```

That produces `pakua.exe` (the program) and `pakua-host.exe` (the browser
helper). The installer is built with NSIS from `crates/egui-app/installer.nsi`.

## Licence and credits

The download engine and the browser add-in come from **Pakua Download**, by
Pakua (Pakua Tech), and are used here under the terms in [LICENSE](LICENSE).
This program is a different interface drawn over that engine, and it is not the
original project and is not published by its author.

Open source components and their licences are listed in
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
