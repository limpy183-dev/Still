## What's new in v2.1.3

- **Windows protection starts on PCs without the AppLocker PowerShell module.** Some Windows builds ship without it and can't get it back (issue #3: "The specified module 'AppLocker' was not loaded"). On Windows Home, Still Guard now builds the app-blocking rules itself and hands them to Windows, with the same safety checks and the same release. PCs that have the module work exactly as before. Other editions without the module get a clear message.
- **Progress period buttons drive the cards.** In Your progress, 7 / 30 / 90 days / All time now also change the total focus time and completed-session cards. On a period the third card shows your daily average; All time keeps This week.

## Install or update

Download **Still-Setup** below and run it. It installs Still for your Windows account (no administrator approval needed), or updates an existing installation (including Still 1.x) while keeping your preferences, alerts, to-dos and history.

Still isn't code-signed yet, so Windows SmartScreen may show "Windows protected your PC". Choose **More info → Run anyway**.

Requires Windows 10 version 2004+ or Windows 11 (x64).

**Browser extension:** get [Still · Website focus](https://chromewebstore.google.com/detail/gkkjcgapilgkjafncmbkgcijnoijgejb) from the Chrome Web Store for Chrome and Edge.

**Android preview (for testing):** `Still-Android-preview` is an early test build for Android 11+. It isn't a finished release yet. See [Still for Android](https://github.com/limpy183-dev/Still/blob/main/docs/android.md) for setup.
