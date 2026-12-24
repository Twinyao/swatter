<img src="docs/art/head.svg" width="100%" alt="">

<div align="center">

**English** · [Русский](README.ru.md)

<img src="docs/art/logo.svg" width="560" alt="Swatter">

**A program froze? Swat it.**

Swatter lives in the Windows tray and kills hung programs with a hotkey or a single click.

<img src="docs/art/badge-windows.svg" height="42" alt="Windows 10 and 11">
<img src="docs/art/badge-file.svg" height="42" alt="Made with Rust">
<a href="LICENSE"><img src="docs/art/badge-license.svg" height="42" alt="MIT license"></a>

<a href="../../releases/latest"><img src="docs/art/button.svg" height="74" alt="Download for Windows"></a>

<img src="docs/art/divider.svg" width="78%" alt="">

[About](#about) • [Features](#features) • [Screenshots](#screenshots) • [Hotkeys](#hotkeys) • [Download](#download) • [Details](#details)

</div>

<br>

<h3 id="about" align="center"><picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-left.svg" align="absmiddle" alt=""></picture> <img src="docs/art/icon-about.svg" align="absmiddle" height="40" alt="">&nbsp;About Swatter&nbsp;<img src="docs/art/icon-about.svg" align="absmiddle" height="40" alt=""> <picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-right.svg" align="absmiddle" alt=""></picture></h3>

<img src="docs/art/about.svg" align="right" width="42%" alt="A hung window and a fly swatter above it">

**“Not responding” again?**

<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> <kbd>Alt</kbd> + <kbd>F4</kbd> asks a program to close, and a hung program does not answer.

<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> Task Manager works, but first you have to open it and find the right line.

<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> **Swatter** ends the program you point at, at once.

> [!WARNING]
> The program is terminated, not asked to close. **Unsaved work in it is lost.**

<br clear="all"><br>

<h3 id="features" align="center"><picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-left.svg" align="absmiddle" alt=""></picture> <img src="docs/art/icon-features.svg" align="absmiddle" height="40" alt="">&nbsp;Features&nbsp;<img src="docs/art/icon-features.svg" align="absmiddle" height="40" alt=""> <picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-right.svg" align="absmiddle" alt=""></picture></h3>

<img src="docs/art/keys.svg" align="left" width="45%" alt="Ctrl+Alt+F4 kills the active window">

#### <img src="docs/art/number-1.svg" align="absmiddle" width="42" alt=""> Swat the active window

<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F4</kbd> and it is gone<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> Works over a **full-screen game**<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> Kills even a program started **as administrator**<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> **Your own hotkey** in the settings<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> **No keyboard hooks**, typing is never slowed down

<br clear="all">

<img src="docs/art/trail-1.svg" width="100%" alt="">

<img src="docs/art/click.svg" align="right" width="45%" alt="Win+F4 turns the cursor into a fly swatter">

#### <img src="docs/art/number-2.svg" align="absmiddle" width="42" alt=""> Swat any window

<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> <kbd>Win</kbd> + <kbd>F4</kbd> turns the cursor into a fly swatter<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> **Click** a window or its taskbar button<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> <kbd>Esc</kbd> or the right mouse button cancels<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> **Windows system processes** are never touched

<br clear="all">

<img src="docs/art/trail-2.svg" width="100%" alt="">

<img src="docs/art/undo.svg" align="left" width="45%" alt="A closed program can be started again">

#### <img src="docs/art/number-3.svg" align="absmiddle" width="42" alt=""> Undo a wrong swat

<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> **Click the notification** to start the program again<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> Or use the **tray menu**<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> **No administrator rights**: only the installer needs them<br>
<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> Goes online only when you **check for updates**

<br clear="all">

<h3 id="screenshots" align="center"><picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-left.svg" align="absmiddle" alt=""></picture> <img src="docs/art/icon-shots.svg" align="absmiddle" height="40" alt="">&nbsp;Screenshots&nbsp;<img src="docs/art/icon-shots.svg" align="absmiddle" height="40" alt=""> <picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-right.svg" align="absmiddle" alt=""></picture></h3>

<img src="docs/demo.svg" width="100%" alt="A program hangs, Win+F4 turns the cursor into a fly swatter, one click kills the program, a click on the notification starts it again">

<br><br>

<div align="center">

<img src="docs/settings-light.png" width="49%" alt="Settings in the light theme"> <img src="docs/settings-dark.png" width="49%" alt="Settings in the dark theme">

Light and dark theme, English and Russian.

</div>

<details>
<summary><b>What every setting does</b></summary>
<br>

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

</details>

<br>

<h3 id="hotkeys" align="center"><picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-left.svg" align="absmiddle" alt=""></picture> <img src="docs/art/icon-keys.svg" align="absmiddle" height="40" alt="">&nbsp;Hotkeys&nbsp;<img src="docs/art/icon-keys.svg" align="absmiddle" height="40" alt=""> <picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-right.svg" align="absmiddle" alt=""></picture></h3>

<div align="center">

| Keys | What happens |
| :---: | :---: |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F4</kbd> | Kills the program that owns the active window |
| <kbd>Win</kbd> + <kbd>F4</kbd> | Turns the cursor into a fly swatter: click to kill |

Both can be changed in the settings.

</div>

<br>

<h3 id="download" align="center"><picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-left.svg" align="absmiddle" alt=""></picture> <img src="docs/art/icon-download.svg" align="absmiddle" height="40" alt="">&nbsp;Download&nbsp;<img src="docs/art/icon-download.svg" align="absmiddle" height="40" alt=""> <picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-right.svg" align="absmiddle" alt=""></picture></h3>

The [latest release](../../releases/latest) has two files:

<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> **`swatter-portable.exe`** works without installation: just run it.

<img src="docs/art/bullet.svg" align="absmiddle" width="20" alt=""> **`swatter-setup.exe`** installs Swatter into a folder and drive of your choice, adds it to the Start menu and can turn on **Start with Windows**. Remove it in **Settings → Apps** like any other program.

The icon appears in the tray, click it to open the settings.

> [!NOTE]
> The files are not signed yet, so Windows may warn about an unknown publisher. Choose **More info → Run anyway**.

<br>

<h3 id="details" align="center"><picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-left.svg" align="absmiddle" alt=""></picture> <img src="docs/art/icon-more.svg" align="absmiddle" height="40" alt="">&nbsp;Details&nbsp;<img src="docs/art/icon-more.svg" align="absmiddle" height="40" alt=""> <picture><source media="(max-width: 1200px)" srcset="docs/art/blank.svg"><img src="docs/art/line-right.svg" align="absmiddle" alt=""></picture></h3>

<details>
<summary><b>What it never kills</b></summary>
<br>

Windows system processes, the Start menu and search, File Explorer (it also draws the taskbar), processes that Windows marks as critical, and Swatter itself.

</details>

<details>
<summary><b>Updating</b></summary>
<br>

**Check for updates** in the settings asks GitHub for the latest release. If there is a newer one, **Download** opens its page in the browser. Swatter connects to the internet only when you press this button.

**Installed:** run the new `swatter-setup.exe`. It closes the old version and replaces it.

**Portable:** running a new `swatter-portable.exe` while the old one works only opens the settings of the old one. Exit Swatter from the tray, put the new file into the same folder to keep the settings, and run it. If its name or folder is different, turn **Start with Windows** on again.

</details>

<details>
<summary><b>Limits</b></summary>
<br>

- A program is started again with the same arguments, but its working folder is the folder of its `.exe`.
- If the program had administrator rights, Windows asks for your permission before it starts again.
- If you start Swatter or its installer with **Run as administrator**, the programs that Swatter starts again get administrator rights too.
- The swatter cannot be used over a game in exclusive full screen. Use the hotkey there.
- One taskbar button can stand for several separate copies of a program. Swatter does not guess and asks to click the window instead.

</details>

<details>
<summary><b>Build from the source code</b></summary>
<br>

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

</details>

<details>
<summary><b>Checks</b></summary>
<br>

```bash
./dev.sh fmt --check
./dev.sh clippy --all-targets
./dev.sh test
```

Tests kill only the processes they start. To try Swatter safely, open a window that does not respond:

```bash
./dev.sh run --example hung
```

</details>

<br>

<div align="center">

<img src="docs/art/divider.svg" width="78%" alt="">

Copyright © 2026 [Twinyao](https://github.com/Twinyao) · [MIT license](LICENSE)

</div>

<img src="docs/art/foot.svg" width="100%" alt="">
