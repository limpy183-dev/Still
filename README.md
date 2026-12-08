<div align="center">
  <img src="assets/still.png" alt="Still app icon" width="88" />
  <h1>Still</h1>
  <p><strong>Your time. On purpose.</strong></p>
  <p>A quieter space for your attention.<br />Block distracting apps and websites, make a little plan, and settle into focus.</p>
  <p>
    <a href="https://stillfocus.fyi/home">Website</a> ·
    <a href="https://github.com/limpy183-dev/Still/releases/latest"><strong>Download for Windows</strong></a> ·
    <a href="#get-started">Get started</a> ·
    <a href="#take-a-look">Screenshots</a> ·
    <a href="docs/user-guide.md">User guide</a>
  </p>
  <p>Windows 10 / 11 · x64 · No account required · MIT licensed</p>
  <p><sub>Browser extension for Chrome &amp; Edge: <a href="https://chromewebstore.google.com/detail/gkkjcgapilgkjafncmbkgcijnoijgejb"><strong>Still · Website focus</strong> on the Chrome Web Store</a> · works on its own or with the Windows app</sub></p>
  <p><sub>Also on Android 11+ as an early preview: <a href="https://stillfocus.fyi/download#android">download the APK</a> · <a href="docs/android.md">Still for Android</a></sub></p>
</div>

[![Still Focus space: a 50-minute timer, selected distractions, and an optional pause before ending early](docs/images/focus-space.png)](docs/images/focus-space.png)

*The real Still interface in demo mode. Screenshots use sample data; preview mode never blocks apps or websites. Click any screenshot to open it at full size.*

## New in Still 2.2.4

**Update** inside Still works again: it could stop with "Still's files are in use". [See the 2.2.4 release](https://github.com/limpy183-dev/Still/releases/tag/v2.2.4).

Earlier, in 2.2.3: Installing or updating Still now cleans up files that older versions left behind. [See the 2.2.3 release](https://github.com/limpy183-dev/Still/releases/tag/v2.2.3).

In 2.2.2: Still checks for a new version when it opens, and **Update** next to the date installs it for you. [See the 2.2.2 release](https://github.com/limpy183-dev/Still/releases/tag/v2.2.2).

In 2.2.1: On **Time limits**, your websites now come first, with **a pause before you quit** below them. [See the 2.2.1 release](https://github.com/limpy183-dev/Still/releases/tag/v2.2.1).

In 2.2.0: Two optional ways to make giving in harder: **a pause before you quit** makes looser daily limits wait, and **a password someone else keeps** is needed to end a session early or loosen limits ([how they work](docs/user-guide.md#harder-to-undo)). Still Guard is also harder to tamper with. [See the 2.2.0 release](https://github.com/limpy183-dev/Still/releases/tag/v2.2.0).

In 2.1.3: Windows protection now starts on Windows Home PCs that have no AppLocker PowerShell module: Still Guard builds the app-blocking rules itself there. In Your progress, the period buttons also drive the total focus time, completed-session and daily-average cards. [See the 2.1.3 release](https://github.com/limpy183-dev/Still/releases/tag/v2.1.3).

In 2.1.2: Still Guard releases every app block if antivirus deletes its script, instead of leaving apps blocked. [See the 2.1.2 release](https://github.com/limpy183-dev/Still/releases/tag/v2.1.2).

In 2.1.1: quieter in the background, an Animation frame rate setting, your own end-of-session sound, and alarms that block only when you press **Let’s focus**. [See the 2.1.1 release](https://github.com/limpy183-dev/Still/releases/tag/v2.1.1).

Earlier, in 2.1.0: backup export and import, weekly alerts, Enter to act on a focus session, a smoother focus ring, independent scrolling panes and Windows notifications with Still’s name and logo. [See the 2.1.0 release](https://github.com/limpy183-dev/Still/releases/tag/v2.1.0).

## A little more room for what matters

| Make space for… | What Still does |
| --- | --- |
| **Focused work** | Choose desktop apps, games, Store apps, and websites. Set a session from 1 minute to 24 hours. |
| **A pause before quitting** | Add an optional 1–120 minute wait before ending a session early. |
| **A quieter browser** | Block domains in Chrome and Edge, choose a block screen, and set daily website limits or bedtime. |
| **A small plan** | Keep a local to-do list with checkboxes, headings, notes, a keyboard-friendly `/` menu, and hold-to-select for bulk delete and reordering. |
| **Something new** | Note one new thing you will do today, or one you already did, on its own page. A calendar tracks them and matches the one in Your progress. Nothing is blocked. |
| **A helpful reminder** | Schedule one-time, daily, weekday, or weekly alerts, with optional blocking, sounds (including your own from an AlertSounds folder), and media. |
| **Visible progress** | Review session history, daily charts, a calendar, and time spent on your intentions. Export history as JSON. |

**Moving to another PC?** Export and import a backup from Still’s Settings to bring your settings, to-dos, alerts and session history with you. [Backup and migration steps](docs/user-guide.md#install)

[Get started](#get-started) · [Take a look](#take-a-look) · [How a session works](#how-a-session-works) · [Questions](#questions) · [Build and explore](#build-and-explore)

## Get started

1. **Install Still.** Download `Still-Setup-<version>.exe` from the [latest release](https://github.com/limpy183-dev/Still/releases/latest), run it, and choose **Install Still**. The app installs for your Windows account without administrator approval.
2. **Choose your distractions.** In Focus space, add apps or websites. For games, select the game's executable as well as its launcher. Save selections as reusable groups in the library.
3. **Prepare protection.** Enable **Windows protection** once; installing Still Guard requires administrator approval. For websites, also follow the [Chrome / Edge companion setup](docs/website-blocking.md#browser-setup).
4. **Set your intention and start.** Choose a duration and an optional release delay. Save your work first: starting a session closes selected running apps.

> **Windows requirements:** Updated Windows 10 version 2004+ or Windows 11, x64, Windows PowerShell 5.1, .NET Framework 4.8, and the Microsoft Edge WebView2 Runtime (all included with current Windows). Still refuses domain-joined or detected MDM-managed PCs and PCs with existing application-control rules. See [protection and limits](docs/user-guide.md#protection-and-limits).

The build is **not code-signed**, so SmartScreen may show a warning. If you downloaded the release from this repository and want to proceed, choose **More info → Run anyway**. [Installation, updates, and removal →](docs/user-guide.md#install)

### On Android (preview)

An early test build for Android 11 or newer, with sessions, app and website blocking, daily limits and bedtime, block screens, to-dos, history, and alerts. It isn't a finished release yet.

<p>
  <a href="docs/images/android-focus.png"><img src="docs/images/android-focus.png" alt="Still for Android: the Focus page" width="150" /></a>
  <a href="docs/images/android-todos.png"><img src="docs/images/android-todos.png" alt="Still for Android: the to-do list" width="150" /></a>
  <a href="docs/images/android-limits.png"><img src="docs/images/android-limits.png" alt="Still for Android: daily limits and bedtime" width="150" /></a>
  <a href="docs/images/android-progress.png"><img src="docs/images/android-progress.png" alt="Still for Android: your progress" width="150" /></a>
  <a href="docs/images/android-attention.png"><img src="docs/images/android-attention.png" alt="Still for Android: where your attention went" width="150" /></a>
</p>

1. Download `Still-Android-preview-<version>.apk` from the [latest release](https://github.com/limpy183-dev/Still/releases/latest) on your phone and open it.
2. Open **Still Focus**, tap **Turn on app blocking**, and switch Still Focus on under Accessibility. If Android says the setting is restricted, open **App info → ⋮ → Allow restricted settings** and try again.
3. Choose apps and websites, a duration, and an optional release delay, then tap **Start focus**.

Newer previews install over the top and keep your data. Still refuses work profiles and managed phones, and Safe mode always switches its blocking off. [Still for Android →](docs/android.md)

### In Chrome and Edge

[**Still · Website focus**](https://chromewebstore.google.com/detail/gkkjcgapilgkjafncmbkgcijnoijgejb) is free on the Chrome Web Store. On its own, on Windows, Mac, Linux or ChromeOS, it blocks websites during a focus session, sets daily limits and a bedtime, and shows a calm block screen. It only blocks websites, so for more control we recommend using it with Still for Windows, where it becomes the browser companion: **Settings → Set up browser companion** opens the store page, and the app's locked sessions and alerts then cover websites too. [More about the extension](https://stillfocus.fyi/extension) · [Setup](docs/website-blocking.md#browser-setup)

## Take a look

Expand a view to explore more of the app.

<details>
<summary><strong>Focus in progress — a pause before ending early</strong></summary>

The selection, duration, and release delay stay fixed during a session. Request release, wait, then explicitly end the session. You can cancel the request and keep focusing.

[![An active Still focus session with a release countdown and locked session settings](docs/images/active-session.png)](docs/images/active-session.png)

[Read about focus sessions →](docs/user-guide.md#use-the-windows-app)

</details>

<details>
<summary><strong>To-do list — a small plan beside your focus session</strong></summary>

Use `/` to choose a checkbox, tick circle, bullet, numbered item, heading, or note. Edits save automatically on your PC, including while you focus.

[![Still to-do list with a completed task, a heading, a bullet, a numbered item, and a note](docs/images/todos.png)](docs/images/todos.png)

[Learn the keyboard shortcuts →](docs/user-guide.md#to-do-list)

</details>

<details>
<summary><strong>Website limits — daily allowances and a bedtime window</strong></summary>

Choose a daily allowance and whether bedtime applies to each website. These limits work outside focus sessions. You can make loosening them wait, or need a [password someone else keeps](docs/user-guide.md#harder-to-undo).

[![Still website limits with per-site daily allowances and bedtime settings](docs/images/website-limits.png)](docs/images/website-limits.png)

[Set up website blocking →](docs/website-blocking.md)

</details>

<details>
<summary><strong>Your progress — where your attention went</strong></summary>

A session calendar shows the days you focused; choose one to see what you worked on. Beside it, your focus time adds up per task, and a task typed with different capitals still counts as one.

[![Still progress page with a September session calendar and focus time for five tasks](docs/images/progress.png)](docs/images/progress.png)

[See everything on the progress page →](https://stillfocus.fyi/features#progress)

</details>

## How a session works

```mermaid
flowchart TD
    A[Choose apps and websites] --> B[Set duration and optional release delay]
    B --> C[Save your work and start focus]
    C --> D[Selected distractions stay blocked]
    D -->|Session timer expires| G[Distractions released]
    D -->|Request an early end| E[Wait for the configured delay, if any]
    E -->|Cancel request| D
    E -->|Delay has passed| F[Choose End focus session]
    F --> G
    E -->|Session timer expires| G
    classDef calm fill:#eef3e2,stroke:#8b9f61,color:#293126
    classDef finish fill:#293126,stroke:#293126,color:#ffffff
    class A,B,C,D,E,F calm
    class G finish
```

**Waiting does not automatically end a session.** Natural expiry always releases distractions, even if an early-release wait would have lasted longer. Cancelling a release request resets the wait for the next request.

Still Guard uses Windows AppLocker to deny app launches. The browser companion applies Chrome / Edge website rules. Closing the window hides Still in the tray; quitting the interface does not stop an active guard session. Session deadlines persist across Windows restarts. [Enforcement and recovery details →](docs/user-guide.md#protection-and-limits)

## Questions

<details>
<summary><strong>Can I try the interface without blocking anything?</strong></summary>

Yes. On Windows, install [Rust](https://rustup.rs) (with the Visual Studio C++ build tools it asks for), clone the repository and run:

```powershell
git clone https://github.com/limpy183-dev/Still.git
cd Still
cargo run -p still-app -- --demo
```

The interactive demo uses simulated protection and separate preview data. It never blocks real apps or websites.

</details>

<details>
<summary><strong>What stays local, and what uses the network?</strong></summary>

Still has no accounts or telemetry, and its font is bundled locally. Preferences, to-dos, alerts, imported media, and history are stored on your PC. Website logos request selected domains from Google's favicon service and are cached locally. The Windows app contacts GitHub when it opens to check for a newer version, and installs one only when you click **Update**.

[Data storage and security →](docs/user-guide.md#data-and-security)

</details>

<details>
<summary><strong>Do alerts work after I close Still?</strong></summary>

Alerts work while Still is open or in the system tray. Quitting Still stops them unless you turn on **Alarms after you quit** in Settings: Windows Task Scheduler then reopens Still quietly in the tray just before each alert, including after a restart. Sleeping PCs are not woken; an alarm missed while asleep or closed rings when Still next runs. An active guard session continues independently.

[Alert modes, snooze behavior, and scheduling limits →](docs/user-guide.md#alerts)

</details>

<details>
<summary><strong>Is the lock unbreakable?</strong></summary>

No app can guarantee an unbreakable lock against the administrator of the same PC. Administrators can change services, policies, accounts, or the clock. Other browsers, modified executables, and alternative websites can bypass some controls. Still is a focus aid, and its interface makes these limits visible. The same goes for phones: Safe mode, a factory reset, or USB debugging get around the Android preview.

[Windows protection limits](docs/user-guide.md#protection-and-limits) · [Android limits](docs/android.md#limits) · [Browser protection limits](docs/website-blocking.md#enforcement-and-recovery) · [Recovery and removal](docs/user-guide.md#recovery-and-removal)

</details>

## Build and explore

The [Still website](https://stillfocus.fyi/home) is served from `website/` by GitHub Pages. Changes to that folder on `main` deploy automatically through the **Deploy website** workflow; it can also be run manually from Actions. The site uses plain HTML, CSS, and JavaScript, with no install or build step. In repository **Settings → Pages**, the publishing source must be **GitHub Actions**. It is served at the custom domain `stillfocus.fyi` with clean URLs (`/home`, `/guide`, `/privacy`, ...): pages are linked without `.html`, and `index.html` only redirects to `/home`.

Still for Windows is written in **Rust**: the app shows its HTML/CSS/JS screens in the system's **WebView2**, a **Rust Windows service** guards sessions through **PowerShell AppLocker integration**, and a **Chrome / Edge companion** blocks websites. Version 2.0.0 replaced the earlier Electron/C# app; [what changed](docs/rust-port.md).

| I want to… | Start here |
| --- | --- |
| Install, update, or use Still | [User guide](docs/user-guide.md) |
| Set up browser blocking and time limits | [Website blocking](docs/website-blocking.md) |
| Run from source, build an installer, or run checks | [Development guide](docs/development.md) |
| Understand the code layout | [Source map](docs/development.md#source-map) |
| Try the Android preview (sessions, app and website blocking, daily limits, block screens, to-dos, history, alerts) | [Still for Android](docs/android.md) |
| Check enforcement validation limits | [Validation status](docs/development.md#develop-and-verify) |
| Report a bug or suggest an improvement | [GitHub issues](https://github.com/limpy183-dev/Still/issues) |

Live service installation, AppLocker launch denial, browser blocking and recovery after a restart were checked by hand on a real PC for 2.0.0 ([how](docs/rust-port.md#verification)). Run the fixture-based smoke test from the [development guide](docs/development.md#develop-and-verify) on your own PC before relying on strict sessions.

---

<div align="center">
  <p><strong>Less distraction. More possibility.</strong><br />One session at a time.</p>
  <p><a href="https://github.com/limpy183-dev/Still/releases/latest">Download Still</a> · <a href="LICENSE">MIT license</a></p>
</div>
