# Using Still

[← Back to the overview](../README.md) · [Website setup](website-blocking.md) · [Still for Android](android.md) · [Development](development.md)

Install, focus, schedule reminders, and manage Windows protection. Using a phone? See [Android preview](#android-preview).

## Install

1. Download **`Still-Setup-<version>.exe`** from the [latest release](https://github.com/limpy183-dev/Still/releases/latest).
2. Run it and choose **Install Still**. It installs for your Windows account in `%LOCALAPPDATA%\Programs\Still`, adds a **Still Focus** Start menu shortcut (and optionally a desktop shortcut), and needs no administrator approval.
3. The build is not code-signed, so Windows SmartScreen may say it "protected your PC". Choose **More info → Run anyway**.

**Updating:** run the newer setup; it detects the installed version, closes Still for a moment, and replaces it while keeping your preferences, alerts, to-dos, and history. Still checks GitHub when it opens; when a new version is out, an **Update** button appears next to the date. Click it and Still downloads the update, installs it and reopens. (Settings → **Check for updates** checks again any time.) Windows protection keeps running during updates. A browser companion you already set up is refreshed automatically: Still updates its files when it starts, and the companion reloads itself within a minute (blocking rules stay in place).

**Moving to another PC:** Settings → **Export backup** saves your settings, to-dos, alerts (with their sounds and banners) and session history to one `.zip` file. On the other PC, install Still and use **Import backup**: your settings, to-dos and alerts become the backup's, and its sessions are added to the history there. What was on that PC is saved first as `before-import.zip` in `%APPDATA%\still-focus`, before Still applies the import. Set up Windows protection and the browser companion on the new PC. Add any blocked apps again if they are installed at different paths.

**Uninstalling:** Windows Settings → Apps → Installed apps → Still. You can choose to also remove Still Guard (administrator approval; not possible during an active focus session) and your data.

Already using the portable build? Just run the installer; your data carries over.

## Use the Windows app

1. Choose **Add applications**. Still discovers desktop apps, running windowed apps, and eligible installed Microsoft Store packages. You can also browse directly to one or more `.exe` files. Select a game's executable as well as its launcher.
2. Set a duration of **1–1,440 minutes** and, optionally, a release delay of **1–120 minutes**. Save app selections as reusable groups in the library.
3. Enable **Windows protection** once. The Windows administrator prompt installs Still Guard in Program Files and registers an automatic Windows service.
4. Save work in selected apps, then start the session. Selected running apps are closed. The selection, duration, and release delay cannot be changed during a session.
5. To end early, request release, wait the configured period, then choose **End focus session**. Waiting does not automatically end a session. Cancelling a release request restores the lock; a new request starts a new full wait. Natural session expiry always releases apps, even if a release wait would have lasted longer.

Closing the window hides it in the system tray. Quitting the UI does not stop the guard. Timers and release requests are persisted and survive restarting Windows. Session history, JSON export, completion notifications, reduced motion, accessibility options, and launch at sign-in are included.

**Accessibility:** at the bottom of Settings, **Made to fit you** has a **Text size** menu (100%, 115%, 130%, 150%, 175%) that scales the whole app, so the layout rearranges itself to fit and a small window shows less at once; **High contrast** (black on white, strong borders); **Easier-to-read font** (Atkinson Hyperlegible, made by the Braille Institute so similar letters are easy to tell apart; bundled with Still); **Stronger focus outlines** for keyboard use; **A gentler pace** (reduce motion); and **Reset accessibility**. Alarm screens follow these choices. They apply immediately and are saved on this PC.

**Session sound and animation rate:** in Settings, **Choose sound** picks an audio file (MP3, WAV, M4A and others) that plays when a focus session ends, instead of Windows’ default sound; **Listen** previews it and **Use default** goes back. It is included in backups, and your scheduled alerts keep their own sounds. **Animation frame rate** (your display’s rate, 60 or 30 frames a second) trades smoothness of the slow ambient animations for less graphics work. Whatever you choose, Still holds those animations still while its window is minimized, in the tray or covered by other windows, so it uses almost no processor time in the background.

Keep the portable executable in a stable location if you enable launch at sign-in. This is an unsigned local build; Windows may show a publisher prompt.
The packaged app creates a **Still Focus** Start Menu shortcut so Windows can identify its notifications; moving the portable executable updates that shortcut on the next launch.

## Website blocking

Chrome and Edge website selections, logos, custom block screens, redirects, and scheduled website blocks are supported. Set up the browser companion once in Settings. The companion also works on its own, from its toolbar icon, in any Chrome or Edge browser. See [website setup, enforcement, and limits](website-blocking.md).

## Harder to undo

**A pause before you quit** (at the bottom of **Time limits**, off unless you turn it on): choose a wait of 1–120 minutes. Anything stricter applies at once. Anything looser (more time, a removed website, a later bedtime, a shorter wait, or turning the pause off) happens after the wait. **Keep my current limits** cancels it. A waiting change applies only while Still is open; the system tray counts.

**A password someone else keeps** (in **Settings**, under Windows protection): have someone you trust type a password of 6–128 characters, and don't watch. It needs Windows protection, so setting it may ask for an administrator. While it is set:

- Ending a session early needs the password, and then ends it at once.
- Loosening a daily limit or bedtime needs the password.
- Blocking alarms can't be snoozed, and protection can't be removed.

Whoever sets it gets a **recovery code**, shown once, that works anywhere the password does. If both are lost, **I don't have the password** lifts the lock after 24 hours (**Keep the password** cancels that). Five wrong tries pause further ones for five minutes.

Neither is unbreakable. Daily limits are enforced by the browser companion, so turning the companion off or using another browser gets around them, and a Windows administrator can release everything (see [recovery and removal](#recovery-and-removal)).

## To-do list

Open **To-do list** in the sidebar. Type `/` at the start of a line or after a space to choose a checkbox, tick circle, bullet, numbered item, heading, or note. Keep typing to filter; use the arrow keys and Enter or click a format. Escape dismisses the menu. Enter creates another line, and Backspace on an empty line removes it. Checkboxes and circles can be checked off independently.

Hold a line for half a second (or right-click it, or press Shift+F10) to enter selection mode. Click lines to select them, or use **Select all**, then **Delete** to remove them together; **Undo delete** in the footer brings them back for 15 seconds. In selection mode each line shows a ⌃⌄ handle: drag it to move the line, or focus it and press the up and down arrow keys. **Cancel** or Escape leaves selection mode.

The Windows app saves edits automatically with your local preferences, including during focus sessions. The list supports up to 500 lines of 2,000 characters each. Browser-only previews do not save edits. Run `npm run test:todos` to check formatting, editing, completion, and persistence.

## Something new

Open **Something new** in the sidebar. It asks one question: what new thing will you do today? Type it and choose **I’ll do it** (or press Enter) to plan it, or **I already did it** to log something you have finished. Nothing starts a focus session or blocks anything; it is only for keeping track.

The calendar below marks every day that has something new on it (a green dot for done, a tan dot for planned). Choose a day to see its list, tick an item when you have done it, or delete it. New things go on the chosen day, so pick an earlier day to log something you did then, or a later day to plan ahead. Something already done can't go on a future day.

**Your progress** has a **Something new** section with the same calendar and list. They share the same entries, month and chosen day, so a change in one shows in the other. Entries are saved with your preferences (up to 3,000, 120 characters each), and `npm run test:new` checks the page.

## Alerts

Open **Alerts → New alert** to schedule a task once, daily, on weekdays, or weekly. Weekly alerts repeat on the weekday of the chosen start date. Set a duration of 1–1,440 minutes or an end time; ranges can cross midnight. Each alert can use the current Focus space app selection, an independent selection (with **Copy current selection**), or no blocking.

Choose **Full attention** (all displays, above regular apps, with sound), **Focus card** (a smaller window above apps), or **Quiet reminder** (a dismissible Windows notification). Four built-in sounds, silent reminders, volume control, and imported audio/video sound files are included. To add your own sounds, choose **Open AlertSounds folder** in the alarm editor (it is `%APPDATA%StillAlertSounds`) and drop files in; they appear in the **Alarm sound** list the next time you open the editor. Full attention requires sound. Full-screen and card alarms support images, GIFs, and muted video banners. Files are copied locally, up to 200 MB each; codec support varies, so MP3/WAV and H.264 MP4 are recommended. Preview and Listen never block apps.

Alerts run while Still is open or in the tray. Quitting Still stops them unless Settings → **Alarms after you quit** is on: Still then keeps one Windows scheduled task ("Still Alerts", for your account only, no administrator approval) set 30 seconds before the next alert, which reopens Still quietly in the tray to ring it, and the tray's Quit item says alerts still ring. Turning the setting off, or uninstalling Still, removes the task. Sleeping PCs are not woken. An alarm missed while Still was closed or the PC was asleep rings when Still next runs, marked as a late reminder; only a still-active focus window starts blocking. Saving an alert, or switching one on, never rings a window that has already ended; it starts from the next one. Recurring alarms use local wall-clock time, including daylight-saving changes, and already-delivered occurrences are not replayed after a clock rollback.

Alarms that block apps or websites start blocking, and count toward **Your progress**, only when you press **Let’s focus** on the alarm (or click its notification). Snooze and Dismiss start nothing, so ignoring a ringing alarm blocks nothing. Reminder-only alarms count only if Settings → **Reminders count as focus** is on and you press **Let’s focus** on the alarm: the rest of its focus window is added as a completed session ("From an alarm · nothing blocked") once the window ends. These entries are saved in `alarm-focus.json` next to `alerts.json`, can be archived or deleted like other sessions, and need Windows protection to be connected, like the rest of Your progress.

Saving or enabling an alert with app blocking checks Windows protection and installs/updates it if needed (Windows may ask for administrator approval). Existing alerts show a **Prepare / update app blocking** warning in the Alerts list if protection is not ready. Save your work: scheduled blocking closes selected running apps automatically. An existing focus session is never replaced; another alert waits and starts only if its window is still open. Its deadline stays fixed. Unavailable protection is reported in the alert list. The list highlights running alarms and snoozed reminders with their exact next alert time, and shows confirmed active blocking separately from selected apps. A ringing alarm blocks nothing until you press Let’s focus, and Snooze and Dismiss leave your apps open; a snoozed alarm rings again after five minutes and asks again, and a reminder after the chosen end time cannot start blocking. Once blocking has started, dismissal, pause, edits, and deletion do not release the session. End sessions through Focus space as usual.

Alarm audio stops after one minute (six seconds for notifications), overlays dismiss after five minutes, and Escape dismisses an overlay when Dismiss is shown. Each alarm has a snooze limit (blank for unlimited, 0 to hide Snooze) and a Show/Hide Dismiss setting. The snooze count resets for each scheduled occurrence. Windows notification settings still apply. Secure Windows screens and some exclusive full-screen apps may appear above alarms. Schedules and delivery state are stored atomically in `alerts.json` alongside preferences; imported media lives in `alert-media/`. Run `npm run test:alerts` for the native preview/scheduler integration checks.

## Protection and limits

The guard uses **Windows AppLocker**, not a foreground process-killing loop. Desktop selections receive exact path and file-hash deny rules. Where Windows exposes a sufficiently specific signed identity, publisher/product/binary rules also cover signed updates. Store selections use package publisher and product identity across versions. Rules target the Windows account that installed the guard. Already-running selected processes are closed only for that account.

This blocks ordinary process launches regardless of whether they originate from Explorer, a shortcut, a launcher, or a command line. File hashes also identify renamed, unchanged copies. Essential Windows components, Still itself, framework packages, and non-removable system packages cannot be selected.

**No app can guarantee an unbreakable lock against the administrator of the same PC.** An administrator can stop/remove the service, change policy or time, or use another account. Modified or differently identified desktop binaries, another operating system, remote games, and equivalent web services are not an absolute security boundary. Blocking a launcher alone does not identify every game it can launch; select those games too. The UI makes these limits visible.

Requires an updated Windows 10 version 2004+ or Windows 11, x64, Windows PowerShell 5.1, .NET Framework 4.8, and the Microsoft Edge WebView2 Runtime (all normally included in current Windows installations). Older Windows 10 installations need the AppLocker edition-enforcement updates. Domain-joined and detected MDM-managed PCs, and PCs with existing application-control rules, are intentionally refused to avoid changing organizational security policy.

Some Windows builds ship without the AppLocker PowerShell module (error: "The specified module 'AppLocker' was not loaded") and cannot get it back with DISM or SFC. Since 2.1.3, on Windows Home, Still Guard then builds the same rules itself and hands them to the same AppLocker service, so protection still starts. Other editions without the module show a clear message instead.

Still adds explicit allow rules for unrelated executables and packages before adding its temporary deny rules; AppLocker otherwise defaults to denying unmatched applications. It verifies the effective policy before reporting a successful start. Cleanup removes only rules carrying Still's reserved name prefix and restores the prior collection mode when the collection has no other rules. Unrelated collections and concurrently added third-party rules are retained. A policy snapshot is stored before applying changes. Application Identity (`AppIDSvc`) is enabled for enforcement.

## Recovery and removal

Normally, finish a session and use **Settings → Remove protection service**. If a password is set, remove it first. Reopening **Enable Windows protection** reconnects an existing stopped guard belonging to the same account.

If the UI cannot connect, open Windows Services and check **Still Focus Guard**. If Windows refuses to release rules, the guard reports the error and retries. An administrator can use this emergency command in an **elevated PowerShell** window:

```powershell
& "$env:ProgramFiles\Still Guard\Still.Guard.exe" --recover
```

This deliberately overrides a session and any password, stops and unregisters Still Guard, and removes Still's rules. It does not erase preferences/history or delete unrelated application-control rules. `--uninstall` refuses an unexpired session. If a service is being deleted, close Windows Services before reinstalling. A full disk or damaged Windows application-control components must be repaired before rule cleanup can succeed.

## Data and security

- No accounts or telemetry. The font is bundled locally. Website logos request only the selected domain from Google’s favicon service and are cached locally; offline sites use a letter icon.
- The screens run in WebView2 with a restrictive Content Security Policy, blocked navigation and new windows, and only Still's own page can call the app, through allowlisted requests that are validated before use.
- The service runs as LocalSystem; its named pipe is restricted to its owner, SYSTEM, and administrators, with network access denied. Requests are bounded and validated again in the native service.
- Guard state is stored atomically in `%ProgramData%\Still\state.json`. Its directory and `%ProgramFiles%\Still Guard` are writable only by administrators and SYSTEM. The installing user receives read access.
- UI preferences are in `%APPDATA%\still-focus`. UI preferences do not control an active session. The guard retains up to 500 recent sessions, pruning older entries when the state reaches its 700,000-character budget.

## Android preview

Still for Android is an early test build for Android 11 or newer. It isn't a finished release yet. It has the same pages as the Windows sidebar in a bar at the bottom (**Focus**, **To-dos**, **Alerts**, **Limits**, **Progress**), and sessions, release delays, website limits, bedtime, alerts and to-dos follow most of the same rules as on Windows. Android alerts support one-time, daily and weekday schedules.

**Install:**

1. On your phone, download `Still-Android-preview-<version>.apk` from the [latest release](https://github.com/limpy183-dev/Still/releases/latest) or the [download page](https://stillfocus.fyi/download#android), and open it. Allow your browser to install apps if Android asks.
2. Open **Still Focus**, tap **Turn on app blocking**, and switch Still Focus on under Accessibility. If Android says the setting is restricted, open **App info → ⋮ → Allow restricted settings** and try again.
3. Choose apps and websites, a duration, and an optional release delay, then tap **Start focus**. Allow notifications to see the countdown.

**What's different from Windows:**

- There's no AppLocker or Still Guard. An accessibility service sends blocked apps back to the home screen and shows your block screen.
- There's no browser companion to set up. Still reads the address bar of Chrome, Edge, Brave, Vivaldi, Firefox, Samsung Internet and DuckDuckGo. Browsers it can't read are blocked during sessions with websites.
- **Protect Still during the session** (on by default) keeps Still's own Settings and uninstall screens closed until the session ends.
- Still refuses work profiles and phones managed by an organisation, as it refuses managed PCs.
- **Settings** is the sliders button at the top right of every page. It has *Reminders count as focus* and the same **Made to fit you** accessibility options as Windows: text size, high contrast, an easier-to-read font, stronger focus outlines and a gentler pace.

**Updating:** install the newer APK over the old one. Your to-dos, alerts, limits and history stay. If you installed an early debug build, uninstall it once first.

**Recovery:** if anything goes wrong while blocking, Still stops blocking rather than locking you out. Restarting in Android's **Safe mode** always switches Still's blocking off. With USB debugging, this ends a session straight away and keeps your history:

```bash
adb shell am broadcast -n io.github.limpy183dev.still/.Recover
```

**Data:** everything stays on the phone, with no account, cloud backup or phone-to-phone transfer. [Still for Android](android.md) has the full details, including limits, resource use and data files.
