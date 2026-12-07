// Still Guard: the SYSTEM service that enforces focus sessions, the install/uninstall commands that need an
// administrator, and the browser's native-messaging host. The Rust port of native/Guard.cs.
#![windows_subsystem = "windows"]

mod applock;
mod cli;
mod enforce;
mod guard;
mod host;
mod service;

use windows::{
    Win32::UI::{
        Shell::IsUserAnAdmin,
        WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW},
    },
    core::HSTRING,
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Chrome and Edge start the host with the extension's origin as its first argument.
    if args.first().is_some_and(|a| a.starts_with("chrome-extension://")) {
        let (state, prefs) = host::default_paths();
        std::process::exit(host::run(&state, &prefs));
    }
    if args.is_empty() {
        std::process::exit(service::run());
    }
    let result = if !unsafe { IsUserAnAdmin() }.as_bool() {
        Err("Administrator permission is required to install or remove the Windows guard.".to_string())
    } else if let Err(error) = use_system_environment() {
        Err(error)
    } else {
        match (args[0].as_str(), args.len()) {
            ("--install", 2) => cli::install(&args[1]),
            ("--uninstall", _) => cli::uninstall(false),
            ("--recover", _) => cli::uninstall(true),
            _ => Err("Unknown guard command.".to_string()),
        }
    };
    if let Err(message) = result {
        unsafe {
            MessageBoxW(None, &HSTRING::from(message), &HSTRING::from("Still · Windows protection"), MB_OK | MB_ICONERROR);
        }
        std::process::exit(1);
    }
}

/// The administrator commands start with the user's own environment, which Windows builds from their profile and their
/// account can change. ProgramFiles, ProgramData, SystemRoot, PSModulePath or .NET profiler variables there would decide
/// which files run with administrator rights, so use Windows' system variables instead, and only Windows' own
/// PowerShell modules (PowerShell keeps a PSModulePath it is given rather than adding the user's Documents folder).
fn use_system_environment() -> Result<(), String> {
    use windows::Win32::System::Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock};
    let mut block = std::ptr::null_mut();
    unsafe { CreateEnvironmentBlock(&mut block, None, false) }.map_err(|e| format!("Windows could not prepare the administrator environment: {e}"))?;
    let mut system = Vec::new();
    unsafe {
        let mut entry = block as *const u16;
        while *entry != 0 {
            let length = (0..).take_while(|&i| *entry.add(i) != 0).count();
            system.push(String::from_utf16_lossy(std::slice::from_raw_parts(entry, length)));
            entry = entry.add(length + 1);
        }
        let _ = DestroyEnvironmentBlock(block);
    }
    // Still single-threaded here, so changing the environment is sound.
    for (name, _) in std::env::vars_os().collect::<Vec<_>>() {
        unsafe { std::env::remove_var(name) };
    }
    for (name, value) in system.iter().filter_map(|v| v.split_once('=')).filter(|(name, _)| !name.is_empty()) {
        unsafe { std::env::set_var(name, value) };
    }
    unsafe { std::env::set_var("PSModulePath", enforce::system32().join(r"WindowsPowerShell\v1.0\Modules")) };
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "replaces this process's environment, so run it alone: cargo test -p still-guard environment -- --ignored"]
    fn administrator_commands_ignore_the_users_environment() {
        for (name, value) in [("ProgramFiles", r"C:\Users\Public\Fake"), ("PSModulePath", r"C:\Users\Public\Modules"), ("COR_ENABLE_PROFILING", "1")] {
            unsafe { std::env::set_var(name, value) };
        }
        super::use_system_environment().unwrap();
        let machine = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion").unwrap();
        assert_eq!(std::env::var("ProgramFiles").unwrap(), machine.get_value::<String, _>("ProgramFilesDir").unwrap());
        assert!(std::env::var_os("COR_ENABLE_PROFILING").is_none() && std::env::var_os("APPDATA").is_none(), "no user variables");
        assert!(std::env::var("PSModulePath").unwrap().to_lowercase().ends_with(r"\system32\windowspowershell\v1.0\modules"));
        assert!(super::enforce::powershell_exe().is_file());
    }
}
