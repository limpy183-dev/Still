//! The AppLocker configuration service provider (CSP), through WMI: the way Windows Home takes AppLocker rules,
//! since it ignores local Group Policy. This is what `Get-CimInstance` / `New-CimInstance` / `Set-CimInstance` /
//! `Remove-CimInstance` do in `policy.ps1`, without PowerShell. Windows only lets SYSTEM write here (the guard
//! service is SYSTEM).
use windows::{
    Win32::System::{
        Com::{
            CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoSetProxyBlanket, CoUninitialize, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
        },
        Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE},
        Variant::VARIANT,
        Wmi::{
            IEnumWbemClassObject, IWbemClassObject, IWbemLocator, IWbemServices, WBEM_FLAG_CREATE_ONLY, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
            WBEM_FLAG_UPDATE_ONLY, WBEM_GENERIC_FLAG_TYPE, WBEM_INFINITE, WbemLocator,
        },
    },
    core::{BSTR, HSTRING, PCWSTR},
};

const NAMESPACE: &str = r"ROOT\CIMV2\MDM\DMMAP";

/// Where Still's rules live in the CSP tree (the same node `policy.ps1` uses, so either mode can release the other's).
pub const PARENT: &str = "./Vendor/MSFT/AppLocker/ApplicationLaunchRestrictions/StillFocus-0d13031f-6337-4f99-95f1-93b1ff9da641";

/// A rule collection kind the CSP takes, with its WMI class and instance id.
#[derive(Clone, Copy)]
pub enum Kind {
    Exe,
    Appx,
}

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Appx, Kind::Exe];

    pub fn class(self) -> &'static str {
        match self {
            Kind::Exe => "MDM_AppLocker_ApplicationLaunchRestrictions01_EXE03",
            Kind::Appx => "MDM_AppLocker_ApplicationLaunchRestrictions01_StoreApps03",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Kind::Exe => "EXE",
            Kind::Appx => "StoreApps",
        }
    }
}

/// One rule-collection instance as the CSP holds it.
pub struct Instance {
    pub parent: String,
    pub policy: String,
    /// The WMI object path, which `delete` needs.
    pub path: String,
}

/// COM for this thread, until dropped.
pub struct Apartment(bool);

impl Apartment {
    pub fn enter() -> Apartment {
        // S_OK / S_FALSE mean this call added a reference to undo; a different apartment type already set up is fine to reuse.
        Apartment(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

fn connect() -> Result<IWbemServices, String> {
    connect_to(NAMESPACE)
}

fn connect_to(namespace: &str) -> Result<IWbemServices, String> {
    unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).map_err(|e| format!("Windows management is unavailable: {e}"))?;
        let services = locator
            .ConnectServer(&BSTR::from(namespace), &BSTR::new(), &BSTR::new(), &BSTR::new(), 0, &BSTR::new(), None)
            .map_err(|e| format!("Windows cannot reach its application-control settings: {e}"))?;
        CoSetProxyBlanket(&services, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, PCWSTR::null(), RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE).map_err(|e| e.to_string())?;
        Ok(services)
    }
}

fn text(object: &IWbemClassObject, name: &str) -> String {
    unsafe {
        let mut value = VARIANT::default();
        if object.Get(&HSTRING::from(name), 0, &mut value, None, None).is_ok() { BSTR::try_from(&value).map(|b| b.to_string()).unwrap_or_default() } else { String::new() }
    }
}

fn set(object: &IWbemClassObject, name: &str, value: &str) -> Result<(), String> {
    unsafe {
        let variant = VARIANT::from(value);
        // CIM type 8 is a string.
        object.Put(&HSTRING::from(name), 0, &variant, 8).map_err(|e| format!("{name}: {e}"))
    }
}

/// Every object of a WMI class.
fn objects_of(services: &IWbemServices, class: &str) -> Result<Vec<IWbemClassObject>, String> {
    unsafe {
        let query = BSTR::from(format!("SELECT * FROM {class}"));
        let rows: IEnumWbemClassObject = services
            .ExecQuery(&BSTR::from("WQL"), &query, WBEM_GENERIC_FLAG_TYPE(WBEM_FLAG_FORWARD_ONLY.0 | WBEM_FLAG_RETURN_IMMEDIATELY.0), None)
            .map_err(|e| format!("Windows could not list its application-control rules: {e}"))?;
        let mut found = Vec::new();
        loop {
            let (mut row, mut count) = ([None::<IWbemClassObject>], 0u32);
            let status = rows.Next(WBEM_INFINITE, &mut row, &mut count);
            if status.is_err() || count == 0 {
                // S_FALSE with no rows is the normal end of the list; a real failure is not.
                return if status.is_err() { Err(format!("Windows could not list its application-control rules: {status:?}")) } else { Ok(found) };
            }
            found.extend(row[0].take());
        }
    }
}

fn instances_of(services: &IWbemServices, kind: Kind) -> Result<Vec<Instance>, String> {
    Ok(objects_of(services, kind.class())?.iter().map(|object| Instance { parent: text(object, "ParentID"), policy: text(object, "Policy"), path: text(object, "__RELPATH") }).collect())
}

/// Every instance of `kind` the CSP holds, whoever put it there.
pub fn list(kind: Kind) -> Result<Vec<Instance>, String> {
    let _com = Apartment::enter();
    instances_of(&connect()?, kind)
}

/// Still's own instance of `kind`, if any.
pub fn ours(kind: Kind) -> Result<Option<Instance>, String> {
    Ok(list(kind)?.into_iter().find(|i| i.parent == PARENT))
}

/// Creates Still's instance of `kind` with this (HTML-encoded) policy, or replaces the policy of the one there.
pub fn put(kind: Kind, policy: &str) -> Result<(), String> {
    let _com = Apartment::enter();
    let services = connect()?;
    let existing = instances_of(&services, kind)?.into_iter().any(|i| i.parent == PARENT);
    unsafe {
        let mut class: Option<IWbemClassObject> = None;
        services.GetObject(&BSTR::from(kind.class()), WBEM_GENERIC_FLAG_TYPE(0), None, Some(&mut class), None).map_err(|e| format!("Windows has no {}: {e}", kind.class()))?;
        let instance = class.ok_or("Windows returned no rule class.")?.SpawnInstance(0).map_err(|e| e.to_string())?;
        set(&instance, "ParentID", PARENT)?;
        set(&instance, "InstanceID", kind.id())?;
        set(&instance, "Policy", policy)?;
        let mode = if existing { WBEM_FLAG_UPDATE_ONLY } else { WBEM_FLAG_CREATE_ONLY };
        services.PutInstance(&instance, WBEM_GENERIC_FLAG_TYPE(mode.0), None, None).map_err(|e| format!("Windows refused the application-control rules: {e}"))
    }
}

/// Removes Still's instance of `kind` (nothing happens if there is none).
pub fn remove(kind: Kind) -> Result<(), String> {
    let _com = Apartment::enter();
    let services = connect()?;
    for instance in instances_of(&services, kind)?.into_iter().filter(|i| i.parent == PARENT) {
        unsafe {
            services.DeleteInstance(&BSTR::from(instance.path), WBEM_GENERIC_FLAG_TYPE(0), None, None).map_err(|e| format!("Windows could not remove its application-control rules: {e}"))?;
        }
    }
    Ok(())
}

/// .NET's `WebUtility.HtmlEncode`, which `policy.ps1` wraps the policy XML in for the CSP.
pub fn html_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    for c in text.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '&' => out.push_str("&amp;"),
            c if (160..=255).contains(&(c as u32)) || c as u32 > 0xFFFF => out.push_str(&format!("&#{};", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// .NET's `WebUtility.HtmlDecode` for the entities `html_encode` writes (and any numeric one).
pub fn html_decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find(';').filter(|e| *e <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let decoded = match entity {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "amp" => Some('&'),
            _ => entity.strip_prefix('#').and_then(|n| if let Some(hex) = n.strip_prefix(['x', 'X']) { u32::from_str_radix(hex, 16).ok() } else { n.parse().ok() }).and_then(char::from_u32),
        };
        match decoded {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_encoding_round_trips_what_the_policy_contains() {
        let xml = r#"<FilePathCondition Path="C:\Games\Tom & Jerry's\a.exe" Name="Café ®" />"#;
        let encoded = html_encode(xml);
        assert_eq!(encoded, "&lt;FilePathCondition Path=&quot;C:\\Games\\Tom &amp; Jerry&#39;s\\a.exe&quot; Name=&quot;Caf&#233; &#174;&quot; /&gt;");
        assert_eq!(html_decode(&encoded), xml);
        assert_eq!(html_decode("a &lt; b &amp;&amp; c &#x41; &unknown; &"), "a < b && c A &unknown; &");
        assert_eq!(html_encode("😀"), "&#128512;");
        assert_eq!(html_decode("&#128512;"), "😀");
    }

    /// Read-only: lists the CSP's application-launch rules. Needs SYSTEM (run in the guard's context), so it is
    /// not part of the normal run: `cargo test -p still-guard --release -- --ignored csp_listing`.
    #[test]
    #[ignore = "needs SYSTEM"]
    fn csp_listing() {
        for kind in Kind::ALL {
            let rows = list(kind).unwrap();
            println!("{}: {} instance(s)", kind.class(), rows.len());
        }
    }

    /// The COM plumbing (connect, query, read and set string properties) against an ordinary WMI class, which
    /// any user can read: the CSP itself only answers SYSTEM.
    #[test]
    fn wmi_plumbing_reads_and_sets_strings() {
        let _com = Apartment::enter();
        let services = connect_to(r"ROOT\CIMV2").unwrap();
        let systems = objects_of(&services, "Win32_OperatingSystem").unwrap();
        assert_eq!(systems.len(), 1);
        assert!(text(&systems[0], "Caption").contains("Windows"), "a string property is read");
        assert!(text(&systems[0], "__RELPATH").starts_with("Win32_OperatingSystem=@"), "the object path is read");
        assert_eq!(text(&systems[0], "NoSuchProperty"), "");
        // A new instance takes strings, including non-ASCII ones.
        let mut class = None;
        unsafe { services.GetObject(&BSTR::from("Win32_Process"), WBEM_GENERIC_FLAG_TYPE(0), None, Some(&mut class), None).unwrap() };
        let fresh = unsafe { class.unwrap().SpawnInstance(0).unwrap() };
        set(&fresh, "Description", "Caf\u{e9} & <rules> \u{1f600}").unwrap();
        assert_eq!(text(&fresh, "Description"), "Caf\u{e9} & <rules> \u{1f600}");
        assert!(set(&fresh, "NoSuchProperty", "x").is_err(), "an unknown property is an error, not silence");
    }

    /// Read-only. Without rights Windows refuses (an error); as SYSTEM it lists. Either way it must return.
    #[test]
    fn listing_returns_instead_of_panicking() {
        for kind in Kind::ALL {
            let _ = list(kind);
        }
    }
}
