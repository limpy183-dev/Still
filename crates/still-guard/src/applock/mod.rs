//! Still's app blocking without the AppLocker PowerShell module, for Windows Home.
//!
//! `policy.ps1` builds AppLocker rules with the module's cmdlets. Some Windows images ship without that module
//! (GitHub issue #3), and then Still could not block apps at all. This does the same work directly: rules are
//! built here (hashes and signer names from `identity`), written to Windows' AppLocker configuration service
//! (`csp`, the route `policy.ps1` already uses on Home), read back to check Windows took them, and released the
//! same way. The guard uses it only when the module is missing; everywhere else `policy.ps1` stays in charge.
//!
//! Home only: other editions take rules through local Group Policy, which needs the module's `Set-AppLockerPolicy`.
pub mod csp;
pub mod identity;

use crate::enforce::{run, system32};
use csp::Kind;
use serde_json::Value;
use std::{
    path::Path,
    time::{Duration, Instant},
};
use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

const PREFIX: &str = "Still Focus / ";
const DESCRIPTION: &str = "Temporary focus rule managed by the Still Windows service.";
const EVERYONE: &str = "S-1-1-0";
pub const NO_MODULE: &str = "This Windows has no AppLocker PowerShell module, which Still needs to block apps on this edition of Windows. Install the latest Windows updates or repair-install Windows, then try again.";
const FOREIGN_RULES: &str = "This PC already has application-control rules. Still will not change an existing policy. Use Still on an unmanaged personal PC.";
const NOT_REMOVED: &str = "Windows has not removed all focus rules. Still will retry automatically.";

/// Whether the guard should use `policy.ps1`, which needs the AppLocker PowerShell module. A file named
/// `native-applock` in the guard's data folder (administrators only can create it) switches to this mode on a
/// PC that has the module, to test it or to work around a module that is installed but broken.
pub fn module_present() -> bool {
    let forced = std::env::var_os("ProgramData").is_some_and(|data| Path::new(&data).join("Still").join("native-applock").exists());
    !forced && system32().join(r"WindowsPowerShell\v1.0\Modules\AppLocker\AppLocker.psd1").is_file()
}

/// Whether PowerShell's error says the module could not be loaded (it fails on the first line of `policy.ps1`).
pub fn module_missing(error: &str) -> bool {
    error.contains("'AppLocker' was not loaded")
}

/// One app to block: its display name and its path (`appx:<package family>` for a Store app).
pub struct Target {
    pub name: String,
    pub path: String,
}

/// A desktop app with what its rules match.
struct Desktop {
    name: String,
    path: String,
    hash: identity::FileHash,
    publisher: Option<identity::Publisher>,
}

/// A Store app's package.
struct Package {
    name: String,
    publisher: String,
    product: String,
    location: String,
}

// ---------- rule XML (the same rules `policy.ps1` writes) ----------

/// How an XML attribute value is written (`XmlElement.OuterXml`).
fn attribute(value: &str) -> String {
    value.chars().fold(String::with_capacity(value.len()), |mut out, c| {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' => out.push_str("&#xA;"),
            '\r' => out.push_str("&#xD;"),
            '\t' => out.push_str("&#x9;"),
            c => out.push(c),
        }
        out
    })
}

fn rule(tag: &str, name: &str, description: &str, sid: &str, action: &str, conditions: &str) -> String {
    format!(
        r#"<{tag} Id="{}" Name="{}" Description="{}" UserOrGroupSid="{sid}" Action="{action}"><Conditions>{conditions}</Conditions></{tag}>"#,
        uuid::Uuid::new_v4(),
        attribute(&format!("{PREFIX}{name}")),
        attribute(description)
    )
}

fn publisher_condition(publisher: &str, product: &str, binary: &str) -> String {
    format!(
        r#"<FilePublisherCondition PublisherName="{}" ProductName="{}" BinaryName="{}"><BinaryVersionRange LowSection="0.0.0.0" HighSection="*" /></FilePublisherCondition>"#,
        attribute(publisher),
        attribute(product),
        attribute(binary)
    )
}

/// The `Exe` and `Appx` rule collections: allow everything, then deny the selected apps (by path, by file
/// identity so a renamed copy is caught, and by signer so an updated version is caught).
fn collections(owner: &str, desktop: &[Desktop], packages: &[Package]) -> (String, String) {
    let mut exe = String::from(r#"<RuleCollection Type="Exe" EnforcementMode="Enabled">"#);
    exe.push_str(&rule("FilePathRule", "Allow other executables", DESCRIPTION, EVERYONE, "Allow", r#"<FilePathCondition Path="*" />"#));
    for app in desktop {
        exe.push_str(&rule("FilePathRule", &app.name, DESCRIPTION, owner, "Deny", &format!(r#"<FilePathCondition Path="{}" />"#, attribute(&app.path))));
        let file = Path::new(&app.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let hash = format!(r#"<FileHashCondition><FileHash Type="SHA256" Data="{}" SourceFileName="{}" SourceFileLength="{}" /></FileHashCondition>"#, app.hash.data, attribute(&file), app.hash.length);
        exe.push_str(&rule("FileHashRule", &format!("{} (file identity)", app.name), "", owner, "Deny", &hash));
        if let Some(signer) = &app.publisher {
            exe.push_str(&rule("FilePublisherRule", &format!("{} (signed identity)", app.name), "", owner, "Deny", &publisher_condition(&signer.name, &signer.product, &signer.binary)));
        }
    }
    exe.push_str("</RuleCollection>");
    let mut appx = String::from(r#"<RuleCollection Type="Appx" EnforcementMode="Enabled">"#);
    appx.push_str(&rule("FilePublisherRule", "Allow packaged applications", DESCRIPTION, EVERYONE, "Allow", &publisher_condition("*", "*", "*")));
    for package in packages {
        appx.push_str(&rule("FilePublisherRule", &package.name, DESCRIPTION, owner, "Deny", &publisher_condition(&package.publisher, &package.product, "*")));
    }
    appx.push_str("</RuleCollection>");
    (exe, appx)
}

// ---------- reading the policy back ----------

/// Whether a collection's opening tag says it is enforced.
fn enforced(collection: &str) -> bool {
    let tag = collection.split('>').next().unwrap_or("").replace('\'', "\"");
    tag.contains(r#"EnforcementMode="Enabled""#)
}

/// What Windows must hold after `collections` was written, as text the stored copy has to contain.
fn expected_in_exe(desktop: &[Desktop]) -> Vec<String> {
    desktop.iter().flat_map(|app| [format!(r#"Path="{}""#, attribute(&app.path)), format!(r#"Data="{}""#, app.hash.data)]).collect()
}

fn expected_in_appx(packages: &[Package]) -> Vec<String> {
    packages.iter().map(|p| format!(r#"PublisherName="{}""#, attribute(&p.publisher))).collect()
}

/// Whether Windows now holds both collections, enforced, with a rule for every selected app.
fn held(desktop: &[Desktop], packages: &[Package]) -> Result<bool, String> {
    for (kind, needed) in [(Kind::Exe, expected_in_exe(desktop)), (Kind::Appx, expected_in_appx(packages))] {
        let Some(stored) = csp::ours(kind)? else { return Ok(false) };
        let policy = csp::html_decode(&stored.policy);
        if !enforced(&policy) || needed.iter().any(|text| !policy.contains(text)) {
            return Ok(false);
        }
    }
    Ok(true)
}

// ---------- safety checks ----------

fn is_home() -> bool {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|key| key.get_value::<String, _>("EditionID"))
        .is_ok_and(|edition| edition.to_lowercase().starts_with("core"))
}

fn domain_joined() -> bool {
    use windows::Win32::NetworkManagement::NetManagement::{NetApiBufferFree, NetGetJoinInformation, NetSetupDomainName};
    use windows::core::{PCWSTR, PWSTR};
    unsafe {
        let (mut name, mut status) = (PWSTR::null(), Default::default());
        let result = NetGetJoinInformation(PCWSTR::null(), &mut name, &mut status);
        if !name.is_null() {
            let _ = NetApiBufferFree(Some(name.0.cast()));
        }
        result == 0 && status == NetSetupDomainName
    }
}

/// Refuses PCs that already have application control or are managed: Still never changes an existing policy.
/// `rights` says the caller is the SYSTEM service, which can also see rules other tools put in the AppLocker CSP.
fn assert_unmanaged(rights: bool) -> Result<(), String> {
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    // Rules from Group Policy (or the local policy) are keys under SrpV2.
    if let Ok(policy) = machine.open_subkey(r"SOFTWARE\Policies\Microsoft\Windows\SrpV2") {
        for collection in policy.enum_keys().flatten() {
            let Ok(key) = policy.open_subkey(&collection) else { continue };
            for id in key.enum_keys().flatten() {
                let ours = key.open_subkey(&id).and_then(|rule| rule.get_value::<String, _>("Value")).is_ok_and(|xml| xml.contains(PREFIX));
                if !ours {
                    return Err(FOREIGN_RULES.into());
                }
            }
        }
    }
    if rights {
        for kind in Kind::ALL {
            if csp::list(kind)?.iter().any(|i| i.parent != csp::PARENT) {
                return Err(FOREIGN_RULES.into());
            }
        }
    }
    if domain_joined() {
        return Err("Domain-managed PCs are not supported.".into());
    }
    if machine.open_subkey(r"SOFTWARE\Microsoft\PolicyManager\Providers").is_ok() {
        if let Ok(enrollments) = machine.open_subkey(r"SOFTWARE\Microsoft\Enrollments") {
            let managed = enrollments.enum_keys().flatten().any(|id| enrollments.open_subkey(id).and_then(|e| e.get_value::<String, _>("ProviderID")).is_ok_and(|p| p == "MS DM Server"));
            if managed {
                return Err("This PC is managed by an organization. Still will not modify its application-control policy.".into());
            }
        }
    }
    Ok(())
}

// ---------- the actions ----------

pub fn check() -> Result<(), String> {
    if !is_home() {
        return Err(NO_MODULE.into());
    }
    assert_unmanaged(false)
}

fn desktop_target(target: &Target) -> Result<Desktop, String> {
    let path = Path::new(&target.path);
    let hash = identity::file_hash(path).map_err(|_| format!("Windows could not identify {}. Choose its actual executable.", target.name))?;
    Ok(Desktop { name: target.name.clone(), path: target.path.clone(), hash, publisher: identity::publisher(path) })
}

/// The installed Store package with this family name for `owner`, unless it is a Windows component.
fn package_target(owner: &str, target: &Target) -> Result<Package, String> {
    use windows::{ApplicationModel::PackageSignatureKind, Management::Deployment::PackageManager, core::HSTRING};
    let unavailable = || format!("This package is unavailable or is a protected Windows component: {}", target.name);
    let family = target.path.strip_prefix("appx:").unwrap_or_default();
    let _com = csp::Apartment::enter();
    let windows_dir = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()).to_lowercase();
    let manager = PackageManager::new().map_err(|e| e.to_string())?;
    let packages = manager.FindPackagesByUserSecurityId(&HSTRING::from(owner)).map_err(|e| e.to_string())?;
    for package in packages {
        let Ok(id) = package.Id() else { continue };
        if !id.FamilyName().is_ok_and(|f| f.to_string().eq_ignore_ascii_case(family)) {
            continue;
        }
        let name = id.Name().map(|n| n.to_string()).unwrap_or_default();
        let location = package.InstalledPath().map(|p| p.to_string()).unwrap_or_default();
        let lower = name.to_lowercase();
        let protected = ["microsoft.windowsstore", "microsoft.desktopappinstaller", "microsoft.sechealthui", "microsoft.windowsterminal", "openai.codex"].iter().any(|p| lower.contains(p));
        if package.IsFramework().unwrap_or(false)
            || package.IsResourcePackage().unwrap_or(false)
            || package.SignatureKind().unwrap_or(PackageSignatureKind::None) == PackageSignatureKind::System
            || location.is_empty()
            || location.to_lowercase().starts_with(&windows_dir)
            || protected
        {
            return Err(unavailable());
        }
        return Ok(Package { name: target.name.clone(), publisher: id.Publisher().map(|p| p.to_string()).unwrap_or_default(), product: name, location });
    }
    Err(unavailable())
}

fn app_id_service() -> Result<(), String> {
    let sc = system32().join("sc.exe");
    run(&sc, &["config".into(), "AppIDSvc".into(), "start=".into(), "auto".into()]).map_err(|_| "Windows could not configure the Application Identity service.".to_string())?;
    // 1056: it was already running.
    if let Err(e) = run(&sc, &["start".into(), "AppIDSvc".into()]) {
        if !e.contains("1056") {
            return Err(format!("Windows could not start the Application Identity service. {e}"));
        }
    }
    let deadline = Instant::now() + Duration::from_secs(15);
    while !run(&sc, &["query".into(), "AppIDSvc".into()]).is_ok_and(|text| text.contains("RUNNING")) {
        if Instant::now() > deadline {
            return Err("The Application Identity service did not start.".into());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}

/// The SID (as text) of the user a process runs as.
fn process_owner(process: windows::Win32::Foundation::HANDLE) -> Option<String> {
    use windows::{
        Win32::{
            Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree},
            Security::{Authorization::ConvertSidToStringSidW, GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser},
            System::Threading::OpenProcessToken,
        },
        core::PWSTR,
    };
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let mut needed = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
        // TOKEN_USER holds a pointer into this buffer, so it has to be 8-byte aligned.
        let mut buffer = vec![0u64; (needed as usize).div_ceil(8).max(1)];
        let sid = GetTokenInformation(token, TokenUser, Some(buffer.as_mut_ptr().cast()), needed, &mut needed).ok().and_then(|()| {
            let mut text = PWSTR::null();
            ConvertSidToStringSidW((*(buffer.as_ptr() as *const TOKEN_USER)).User.Sid, &mut text).ok()?;
            let sid = text.to_string().ok();
            let _ = LocalFree(Some(HLOCAL(text.0.cast())));
            sid
        });
        let _ = CloseHandle(token);
        sid
    }
}

/// Ends the selected apps' running copies owned by `owner`, after the rules are in place.
fn close_running(owner: &str, desktop: &[Desktop], packages: &[Package]) -> Result<(), String> {
    use windows::{
        Win32::{
            Foundation::{CloseHandle, WAIT_OBJECT_0},
            System::{
                Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS},
                Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject},
            },
        },
        core::PWSTR,
    };
    let paths: Vec<String> = desktop.iter().map(|a| a.path.to_lowercase()).collect();
    let roots: Vec<String> = packages.iter().map(|p| format!("{}\\", p.location.to_lowercase())).collect();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map_err(|e| e.to_string())?;
        let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut victims = Vec::new();
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, entry.th32ProcessID) {
                let mut buffer = [0u16; 1024];
                let mut length = buffer.len() as u32;
                let image = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut length).ok().map(|()| String::from_utf16_lossy(&buffer[..length as usize]).to_lowercase());
                let selected = image.as_ref().is_some_and(|path| paths.contains(path) || roots.iter().any(|root| path.starts_with(root.as_str())));
                if selected && process_owner(process).is_some_and(|sid| sid.eq_ignore_ascii_case(owner)) {
                    victims.push((process, String::from_utf16_lossy(&entry.szExeFile).trim_end_matches('\0').to_string()));
                } else {
                    let _ = CloseHandle(process);
                }
            }
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
        let mut stuck = None;
        for (process, name) in victims {
            let ended = TerminateProcess(process, 0).is_ok() && WaitForSingleObject(process, 5000) == WAIT_OBJECT_0;
            if !ended && stuck.is_none() {
                stuck = Some(name);
            }
            let _ = CloseHandle(process);
        }
        match stuck {
            Some(name) => Err(format!("Unable to close {}. Close it yourself and try again.", name.trim_end_matches('\0'))),
            None => Ok(()),
        }
    }
}

pub fn apply(data: &Path, owner: &str, apps: &[Target]) -> Result<(), String> {
    if !is_home() {
        return Err(NO_MODULE.into());
    }
    assert_unmanaged(true)?;
    let (mut desktop, mut packages) = (Vec::new(), Vec::new());
    for target in apps {
        if target.path.starts_with("appx:") {
            packages.push(package_target(owner, target)?);
        } else {
            desktop.push(desktop_target(target)?);
        }
    }
    let (exe, appx) = collections(owner, &desktop, &packages);
    let backup = data.join("policy-before.xml");
    if !backup.exists() {
        std::fs::write(&backup, r#"<AppLockerPolicy Version="1" />"#).map_err(|e| e.to_string())?;
    }
    app_id_service()?;
    // The marker tells every release path (this one, release.ps1, the uninstaller) that Still's rules may be in the CSP.
    std::fs::write(data.join("csp-active"), "Still focus rules").map_err(|e| e.to_string())?;
    csp::put(Kind::Appx, &csp::html_encode(&appx))?;
    csp::put(Kind::Exe, &csp::html_encode(&exe))?;
    let deadline = Instant::now() + Duration::from_secs(10);
    while !held(&desktop, &packages)? {
        if Instant::now() > deadline {
            return Err("Windows did not enable enforcement. No focus session was started.".into());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    close_running(owner, &desktop, &packages)
}

pub fn clear(data: &Path) -> Result<(), String> {
    let marker = data.join("csp-active");
    if marker.exists() {
        for kind in Kind::ALL {
            csp::remove(kind)?;
        }
        for kind in Kind::ALL {
            if csp::ours(kind)?.is_some() {
                return Err(NOT_REMOVED.into());
            }
        }
        std::fs::remove_file(&marker).map_err(|e| e.to_string())?;
    }
    let backup = data.join("policy-before.xml");
    if backup.exists() {
        std::fs::remove_file(backup).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The same actions and payload as `policy.ps1`: `check`, `apply` (`{ owner, apps: [{ name, path }] }`) and `clear`.
pub fn run_action(data: &Path, action: &str, payload: Option<&Value>) -> Result<(), String> {
    match action {
        "check" => check(),
        "clear" => clear(data),
        "apply" => {
            let payload = payload.ok_or("Missing apps.")?;
            let owner = payload["owner"].as_str().ok_or("Missing owner.")?;
            let apps: Vec<Target> = payload["apps"]
                .as_array()
                .ok_or("Missing apps.")?
                .iter()
                .map(|a| Target { name: a["name"].as_str().unwrap_or_default().to_string(), path: a["path"].as_str().unwrap_or_default().to_string() })
                .collect();
            apply(data, owner, &apps)
        }
        _ => Err("Unknown protection action.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desktop(name: &str, path: &str, signed: bool) -> Desktop {
        Desktop {
            name: name.into(),
            path: path.into(),
            hash: identity::FileHash { data: "0xABCDEF".into(), length: 1234 },
            publisher: signed.then(|| identity::Publisher { name: "O=ACME, L=TOWN, S=STATE, C=US".into(), product: "ACME GAME".into(), binary: "GAME.EXE".into() }),
        }
    }

    #[test]
    fn the_rules_allow_everything_then_deny_the_selected_apps() {
        let apps = [desktop("Game & Co", r#"C:\Games\Tom's "Game"\game.exe"#, true), desktop("Plain", r"C:\Apps\plain.exe", false)];
        let packages = [Package { name: "Spotify".into(), publisher: "CN=Spotify AB, O=Spotify AB, C=SE".into(), product: "SpotifyAB.SpotifyMusic".into(), location: r"C:\Program Files\WindowsApps\x".into() }];
        let (exe, appx) = collections("S-1-5-21-1-2-3-1001", &apps, &packages);
        assert!(exe.starts_with(r#"<RuleCollection Type="Exe" EnforcementMode="Enabled"><FilePathRule"#) && exe.ends_with("</RuleCollection>"));
        assert_eq!(exe.matches(r#"Action="Allow""#).count(), 1, "one allow-everything baseline");
        assert_eq!(exe.matches(r#"UserOrGroupSid="S-1-1-0""#).count(), 1);
        assert_eq!(exe.matches(r#"UserOrGroupSid="S-1-5-21-1-2-3-1001" Action="Deny""#).count(), 5, "path+hash+signer for the first app, path+hash for the second");
        assert!(exe.contains(r#"Name="Still Focus / Game &amp; Co (signed identity)""#) && exe.contains(r#"Name="Still Focus / Plain (file identity)""#));
        assert!(exe.contains(r#"Path="C:\Games\Tom's &quot;Game&quot;\game.exe""#), "the path is escaped for an attribute");
        assert!(exe.contains(r#"<FileHash Type="SHA256" Data="0xABCDEF" SourceFileName="plain.exe" SourceFileLength="1234" />"#));
        assert!(exe.contains(r#"PublisherName="O=ACME, L=TOWN, S=STATE, C=US" ProductName="ACME GAME" BinaryName="GAME.EXE""#));
        assert!(!exe.contains("Plain (signed identity)"), "an unsigned app gets no signer rule");
        assert!(appx.starts_with(r#"<RuleCollection Type="Appx" EnforcementMode="Enabled">"#));
        assert!(appx.contains(r#"PublisherName="CN=Spotify AB, O=Spotify AB, C=SE" ProductName="SpotifyAB.SpotifyMusic" BinaryName="*""#));
        assert_eq!(appx.matches(r#"Action="Allow""#).count(), 1);
        // Every rule has its own id.
        let ids: Vec<&str> = exe.split(r#" Id=""#).skip(1).map(|s| &s[..36]).collect();
        assert_eq!(ids.len(), 6);
        assert_eq!(ids.iter().collect::<std::collections::HashSet<_>>().len(), 6);
    }

    #[test]
    fn what_windows_must_hold_is_checked_after_writing() {
        let apps = [desktop("Game", r"C:\Games\game.exe", true)];
        let (exe, _) = collections("S-1-5-21-1-2-3-1001", &apps, &[]);
        assert!(enforced(&exe) && enforced(&csp::html_decode(&csp::html_encode(&exe))));
        assert!(!enforced(&exe.replace("Enabled", "AuditOnly")) && !enforced(&exe.replace("Enabled", "NotConfigured")));
        assert!(enforced(&exe.replace('"', "'")), "Windows may store single quotes");
        let held_text = csp::html_decode(&csp::html_encode(&exe));
        assert!(expected_in_exe(&apps).iter().all(|needed| held_text.contains(needed)));
        assert!(!expected_in_exe(&[desktop("Other", r"C:\Other\other.exe", false)]).iter().all(|needed| held_text.contains(needed)));
    }

    /// Closes only the selected app's copies that belong to the owner, using a throwaway copy of cmd.exe.
    #[test]
    fn closing_running_copies_leaves_other_users_alone() {
        use std::process::{Command, Stdio};
        use windows::Win32::System::Threading::GetCurrentProcess;
        let me = process_owner(unsafe { GetCurrentProcess() }).expect("this process has an owner");
        assert!(me.starts_with("S-1-5-"), "{me}");
        let copy = std::env::temp_dir().join(format!("StillCloseTest-{}.exe", std::process::id()));
        std::fs::copy(system32().join("cmd.exe"), &copy).unwrap();
        let mut child = Command::new(&copy).args(["/c", "ping -n 120 127.0.0.1 >nul"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let app = [Desktop { name: "Test".into(), path: copy.to_string_lossy().into_owned(), hash: identity::FileHash { data: String::new(), length: 0 }, publisher: None }];
        std::thread::sleep(Duration::from_millis(300));
        close_running("S-1-5-21-1-2-3-9999", &app, &[]).unwrap();
        assert!(child.try_wait().unwrap().is_none(), "another user's copy must be left running");
        close_running("S-1-5-21-1-2-3-9999", &[], &[]).unwrap();
        close_running(&me, &[], &[]).unwrap();
        assert!(child.try_wait().unwrap().is_none(), "an app that was not selected must be left running");
        close_running(&me, &app, &[]).unwrap();
        let started = Instant::now();
        child.wait().unwrap();
        assert!(started.elapsed() < Duration::from_secs(5), "the selected copy is closed straight away");
        let _ = std::fs::remove_file(copy);
    }

    #[test]
    fn powershell_module_errors_are_recognised() {
        assert!(module_missing("The specified module 'AppLocker' was not loaded because no valid module file was found in any module directory."));
        assert!(!module_missing("Windows has not removed all focus rules."));
    }

    #[test]
    fn unknown_actions_and_bad_payloads_are_errors() {
        let dir = std::env::temp_dir();
        assert!(run_action(&dir, "explode", None).is_err());
        assert!(run_action(&dir, "apply", None).is_err());
        assert!(run_action(&dir, "apply", Some(&serde_json::json!({ "apps": [] }))).is_err(), "no owner");
    }

    /// Read-only checks that decide whether Still may touch this PC, on this PC.
    #[test]
    fn this_pc_checks_run() {
        println!("module present: {}, home: {}, domain joined: {}, check: {:?}", module_present(), is_home(), domain_joined(), check());
    }

    /// Compares the rules built here with what `policy.ps1 -Action preview` builds for the same apps. The JSON file
    /// named by `STILL_APPLOCKER_PREVIEW` is `{ owner, apps: [{ name, path }], preview: "<path to the preview XML>" }`
    /// (made by `tests/applocker-rules.ps1`). Run: `cargo test -p still-guard --release -- --ignored rules_match --nocapture`.
    #[test]
    #[ignore = "needs STILL_APPLOCKER_PREVIEW"]
    fn rules_match_the_powershell_preview() {
        let Ok(path) = std::env::var("STILL_APPLOCKER_PREVIEW") else { panic!("set STILL_APPLOCKER_PREVIEW") };
        let case: Value = serde_json::from_str(std::fs::read_to_string(path).unwrap().trim_start_matches('\u{feff}')).unwrap();
        let owner = case["owner"].as_str().unwrap();
        let apps: Vec<Target> = case["apps"].as_array().unwrap().iter().map(|a| Target { name: a["name"].as_str().unwrap().into(), path: a["path"].as_str().unwrap().into() }).collect();
        let desktop: Vec<Desktop> = apps.iter().filter(|t| !t.path.starts_with("appx:")).map(|t| desktop_target(t).unwrap()).collect();
        let packages: Vec<Package> = apps.iter().filter(|t| t.path.starts_with("appx:")).map(|t| package_target(owner, t).unwrap()).collect();
        let (exe, appx) = collections(owner, &desktop, &packages);
        let preview = std::fs::read_to_string(case["preview"].as_str().unwrap()).unwrap();
        let normal = |text: &str| -> String {
            let text = text.trim_start_matches('\u{feff}');
            let mut out = String::new();
            let mut rest = text;
            while let Some(at) = rest.find(" Id=\"") {
                out.push_str(&rest[..at]);
                out.push_str(" Id=\"-\"");
                rest = &rest[at + 5 + 36 + 1..];
            }
            out.push_str(rest);
            out.split('>').map(|s| s.trim()).collect::<Vec<_>>().join(">")
        };
        let part = |kind: &str| -> String {
            let start = preview.find(&format!(r#"<RuleCollection Type="{kind}""#)).unwrap();
            let end = start + preview[start..].find("</RuleCollection>").unwrap() + "</RuleCollection>".len();
            preview[start..end].to_string()
        };
        assert_eq!(normal(&exe), normal(&part("Exe")), "Exe collection");
        assert_eq!(normal(&appx), normal(&part("Appx")), "Appx collection");
        println!("rules built here equal policy.ps1's preview for {} app(s)", apps.len());
    }
}
