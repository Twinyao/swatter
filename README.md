<div align="center">

**English** · [Русский](README.ru.md)

<img src="docs/icon.png" width="112" alt="">

# Swatter

**A program froze? Swat it.**

Swatter lives in the Windows tray and kills hung programs with a hotkey or a single click.

![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4)
![Made with Rust](https://img.shields.io/badge/made%20with-Rust-b7410e)
[![MIT license](https://img.shields.io/badge/license-MIT-c62234)](LICENSE)

[**Download**](../../releases/latest) · [Hotkeys](#hotkeys) · [Settings](#settings) · [Limits](#limits) · [Build](#build)

<img src="docs/demo.svg" width="800" alt="A program hangs, Win+F4 turns the cursor into a fly swatter, one click kills the program, a click on the notification starts it again">

</div>

## Why

`Alt+F4` asks a program to close, and a hung program does not answer. Task Manager works, but first you have to open it and find the right line. Swatter ends the program you point at, at once.

- **Point and click.** The cursor becomes a fly swatter. Click a window or its taskbar button.
- **Undo a wrong swat.** Click the notification or use the tray menu to start the program again.
- **Quiet.** It goes online only when you check for updates and has no keyboard hooks, so typing is never slowed down.
- **Careful.** It never touches Windows system processes.
- **No administrator rights.** Only the installer needs them. Swatter itself works without them and still kills a program that you started as administrator.
- **Simple.** Installer or a single portable `.exe`, English and Russian, dark and light theme.

## Hotkeys

| Keys | What happens |
| :---: | --- |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F4</kbd> | Kills the program that owns the active window |
| <kbd>Win</kbd> + <kbd>F4</kbd> | Turns the cursor into a fly swatter: click to kill, <kbd>Esc</kbd> or the right mouse button to cancel |

Both can be changed in the settings.

> [!WARNING]
> The program is terminated, not asked to close. **Unsaved work in it is lost.**

## Download

The [latest release](../../releases/latest) has two files:

- **`swatter-setup.exe`** installs Swatter into a folder and drive of your choice, adds it to the Start menu and can turn on **Start with Windows**. Remove it in **Settings → Apps** like any other program.
- **`swatter-portable.exe`** works without installation: just run it.

The icon appears in the tray, click it to open the settings.

The files are not signed yet, so Windows may warn about an unknown publisher. Choose **More info → Run anyway**.

## Settings

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/settings-dark.png">
  <img src="docs/settings-light.png" alt="Settings window">
</picture>
</div>

| Setting | Default | What it does |
| --- | --- | --- |
| Theme | Same as system | Dark or light |
| Language | Same as system | English or Russian |
| On window close | Ask | Minimize to the tray, exit, or ask every time |
| Start with Windows | off | Starts Swatter at sign-in |
| Close the active window | `Ctrl+Alt+F4` | Hotkey, click the button and press new keys |
| Close the clicked window | `Win+F4` | Hotkey, click the button and press new keys |

A hotkey needs at least two modifier keys, for example `Ctrl+Alt+K`. `F1`–`F12` also work with `Win` alone, and `F13`–`F24`, `Pause` and `ScrollLock` work without modifiers. Mouse buttons cannot be used.

The installed Swatter keeps its settings in `%APPDATA%\Swatter\settings.json`, uninstalling deletes them too. The portable version keeps them next to itself in `swatter-settings.json`.

## What it never kills

Windows system processes, the Start menu and search, File Explorer (it also draws the taskbar), processes that Windows marks as critical, and Swatter itself.

## Updating

**Check for updates** in the settings asks GitHub for the latest release. If there is a newer one, **Download** opens its page in the browser. Swatter connects to the internet only when you press this button.

**Installed:** run the new `swatter-setup.exe`. It closes the old version and replaces it.

**Portable:** running a new `swatter-portable.exe` while the old one works only opens the settings of the old one. Exit Swatter from the tray, put the new file into the same folder to keep the settings, and run it. If its name or folder is different, turn **Start with Windows** on again.

## Limits

- A program is started again with the same arguments, but its working folder is the folder of its `.exe`.
- If the program had administrator rights, Windows asks for your permission before it starts again.
- If you start Swatter or its installer with **Run as administrator**, the programs that Swatter starts again get administrator rights too.
- The swatter cannot be used over a game in exclusive full screen. Use the hotkey there.
- One taskbar button can stand for several separate copies of a program. Swatter does not guess and asks to click the window instead.

## Build

Requires Windows 10 or 11 and Git Bash. `setup.sh` downloads Rust into `.rust` inside the project and changes nothing outside it.

```bash
./setup.sh
./dev.sh build --release
```

The result is `target/release/swatter.exe`. In PowerShell use `.\dev.ps1` instead of `./dev.sh`.

The installer is built with [Inno Setup](https://jrsoftware.org/isinfo.php), which the script downloads into `.inno` inside the project. The results are `swatter-setup.exe` and `swatter-portable.exe` in `target/installer`.

```bash
./installer/build.sh
```

## Checks

```bash
./dev.sh fmt --check
./dev.sh clippy --all-targets
./dev.sh test
```

Tests kill only the processes they start. To try Swatter safely, open a window that does not respond:

```bash
./dev.sh run --example hung
```
