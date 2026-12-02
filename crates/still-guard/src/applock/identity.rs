//! What AppLocker needs to know about an executable, read without the AppLocker PowerShell cmdlets
//! (`Get-AppLockerFileInformation` / `New-AppLockerPolicy`): the hash a hash rule matches, and the signer,
//! product and binary names a publisher rule matches. `tests::fixtures_match_the_cmdlets` compares both with
//! the cmdlets' output.
use std::path::Path;

/// A hash rule's data: `0x` + upper-case SHA-256, and the file's length.
#[derive(Debug, PartialEq, Eq)]
pub struct FileHash {
    pub data: String,
    pub length: u64,
}

/// The names of a publisher rule: all upper case, as AppLocker writes them.
#[derive(Debug, PartialEq, Eq)]
pub struct Publisher {
    pub name: String,
    pub product: String,
    pub binary: String,
}

/// The hash AppLocker's hash rules use. Windows computes it itself (the Authenticode hash for an executable: the
/// checksum and signature are left out, so re-signing does not change it), the way the AppLocker cmdlets do.
pub fn file_hash(path: &Path) -> Result<FileHash, String> {
    use std::os::windows::io::AsRawHandle;
    use windows::{
        Win32::{
            Foundation::HANDLE,
            Security::Cryptography::Catalog::{CryptCATAdminAcquireContext2, CryptCATAdminCalcHashFromFileHandle2, CryptCATAdminReleaseContext},
        },
        core::w,
    };
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let length = file.metadata().map_err(|e| e.to_string())?.len();
    unsafe {
        let mut admin = 0isize;
        CryptCATAdminAcquireContext2(&mut admin, None, w!("SHA256"), None, None).map_err(|e| e.to_string())?;
        let mut size = 32u32;
        let mut hash = [0u8; 32];
        let result = CryptCATAdminCalcHashFromFileHandle2(admin, HANDLE(file.as_raw_handle()), &mut size, Some(hash.as_mut_ptr()), None);
        let _ = CryptCATAdminReleaseContext(admin, 0);
        result.map_err(|e| format!("Windows could not hash {}: {e}", path.display()))?;
        Ok(FileHash { data: format!("0x{}", hash[..size as usize].iter().map(|b| format!("{b:02X}")).collect::<String>()), length })
    }
}

/// One string of an executable's version resource (`ProductName`, `OriginalFilename`, ...), from the file's own
/// (language-neutral) resource: Windows files keep translated names in `.mui` files that AppLocker ignores.
pub fn version_string(file: &Path, key: &str) -> Option<String> {
    use windows::{
        Win32::Storage::FileSystem::{GET_FILE_VERSION_INFO_FLAGS, GetFileVersionInfoExW, GetFileVersionInfoSizeExW, VerQueryValueW},
        core::{HSTRING, PCWSTR},
    };
    unsafe {
        let name = HSTRING::from(file.as_os_str());
        let mut handle = 0u32;
        let size = GetFileVersionInfoSizeExW(GET_FILE_VERSION_INFO_FLAGS(0), &name, &mut handle);
        if size == 0 {
            return None;
        }
        let mut block = vec![0u8; size as usize];
        GetFileVersionInfoExW(GET_FILE_VERSION_INFO_FLAGS(0), &name, Some(0), size, block.as_mut_ptr().cast()).ok()?;
        let (mut pointer, mut length) = (std::ptr::null_mut(), 0u32);
        let translation = if VerQueryValueW(block.as_ptr().cast(), &HSTRING::from("\\VarFileInfo\\Translation"), &mut pointer, &mut length).as_bool() && length >= 4 {
            let pair = std::slice::from_raw_parts(pointer as *const u16, 2);
            format!("{:04x}{:04x}", pair[0], pair[1])
        } else {
            "040904b0".to_string()
        };
        let query = HSTRING::from(format!("\\StringFileInfo\\{translation}\\{key}"));
        if !VerQueryValueW(block.as_ptr().cast(), &query, &mut pointer, &mut length).as_bool() || length == 0 {
            return None;
        }
        PCWSTR(pointer as *const u16).to_string().ok().filter(|s| !s.is_empty())
    }
}

/// `O=..., L=..., S=..., C=...` of the certificate that signed the file (embedded signatures only), the way
/// AppLocker writes a publisher: those four parts in that order, values as they are, upper case.
fn signer(path: &Path) -> Option<String> {
    use std::ffi::c_void;
    use windows::{
        Win32::Security::Cryptography::{
            CERT_CONTEXT, CERT_FIND_SUBJECT_CERT, CERT_INFO, CERT_NAME_ATTR_TYPE, CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED, CERT_QUERY_FORMAT_FLAG_BINARY,
            CERT_QUERY_OBJECT_FILE, CMSG_SIGNER_INFO, CMSG_SIGNER_INFO_PARAM, CertCloseStore, CertFindCertificateInStore, CertFreeCertificateContext,
            CertGetNameStringW, CryptMsgClose, CryptMsgGetParam, CryptQueryObject, HCERTSTORE, PKCS_7_ASN_ENCODING, X509_ASN_ENCODING,
        },
        core::HSTRING,
    };
    unsafe {
        let name = HSTRING::from(path.as_os_str());
        let (mut store, mut message) = (HCERTSTORE::default(), std::ptr::null_mut::<c_void>());
        CryptQueryObject(CERT_QUERY_OBJECT_FILE, name.as_ptr().cast(), CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED, CERT_QUERY_FORMAT_FLAG_BINARY, 0, None, None, None, Some(&mut store), Some(&mut message), None).ok()?;
        let result = (|| {
            let mut size = 0u32;
            CryptMsgGetParam(message, CMSG_SIGNER_INFO_PARAM, 0, None, &mut size).ok()?;
            // CMSG_SIGNER_INFO holds pointers into this buffer, so it has to be 8-byte aligned.
            let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
            CryptMsgGetParam(message, CMSG_SIGNER_INFO_PARAM, 0, Some(buffer.as_mut_ptr().cast()), &mut size).ok()?;
            let signer = &*(buffer.as_ptr() as *const CMSG_SIGNER_INFO);
            let wanted = CERT_INFO { Issuer: signer.Issuer, SerialNumber: signer.SerialNumber, ..std::mem::zeroed() };
            let context = CertFindCertificateInStore(store, X509_ASN_ENCODING | PKCS_7_ASN_ENCODING, 0, CERT_FIND_SUBJECT_CERT, Some(std::ptr::from_ref(&wanted).cast()), None);
            if context.is_null() {
                return None;
            }
            let part = |context: *const CERT_CONTEXT, oid: &[u8]| -> Option<String> {
                let mut text = [0u16; 512];
                let length = CertGetNameStringW(context, CERT_NAME_ATTR_TYPE, 0, Some(oid.as_ptr().cast()), Some(&mut text));
                (length > 1).then(|| String::from_utf16_lossy(&text[..length as usize - 1]))
            };
            let parts: Vec<String> = [("O", &b"2.5.4.10\0"[..]), ("L", b"2.5.4.7\0"), ("S", b"2.5.4.8\0"), ("C", b"2.5.4.6\0")]
                .iter()
                .filter_map(|(key, oid)| part(context, oid).map(|value| format!("{key}={}", value.to_uppercase())))
                .collect();
            let _ = CertFreeCertificateContext(Some(context));
            (!parts.is_empty()).then(|| parts.join(", "))
        })();
        let _ = CertCloseStore(Some(store), 0);
        let _ = CryptMsgClose(Some(message));
        result
    }
}

/// The identity of a publisher rule for a signed executable, or `None` when it is unsigned, signed in a catalog
/// instead of in the file, or has no product / original file name (AppLocker would then match every file).
pub fn publisher(path: &Path) -> Option<Publisher> {
    let name = signer(path)?;
    let product = version_string(path, "ProductName")?.to_uppercase();
    let binary = version_string(path, "OriginalFilename")?.to_uppercase();
    Some(Publisher { name, product, binary })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn temp(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let file = std::env::temp_dir().join(format!("still-identity-{}-{name}", std::process::id()));
        std::fs::write(&file, bytes).unwrap();
        file
    }

    #[test]
    fn a_file_that_is_not_an_executable_gets_a_plain_hash() {
        let file = temp("text.exe", b"not an executable");
        let hash = file_hash(&file).unwrap();
        let _ = std::fs::remove_file(&file);
        assert_eq!(hash.data, format!("0x{}", Sha256::digest(b"not an executable").iter().map(|b| format!("{b:02X}")).collect::<String>()));
        assert_eq!(hash.length, 17);
    }

    #[test]
    fn a_missing_file_is_an_error() {
        assert!(file_hash(Path::new(r"C:\definitely\missing\app.exe")).is_err());
        assert!(publisher(Path::new(r"C:\definitely\missing\app.exe")).is_none());
    }

    /// An unsigned executable has no publisher; a real one gets the same hash however often it is read.
    #[test]
    fn this_test_executable_is_hashed_the_same_twice() {
        let me = std::env::current_exe().unwrap();
        assert_eq!(file_hash(&me).unwrap(), file_hash(&me).unwrap());
        assert!(publisher(&me).is_none(), "a test build is unsigned");
    }

    /// Compares with what the AppLocker cmdlets report for the executables listed in the JSON file named by
    /// `STILL_APPLOCKER_FIXTURES` (made by `tests/applocker-fixtures.ps1`). Run:
    /// `cargo test -p still-guard --release -- --ignored fixtures --nocapture`.
    #[test]
    #[ignore = "needs STILL_APPLOCKER_FIXTURES"]
    fn fixtures_match_the_cmdlets() {
        let Ok(path) = std::env::var("STILL_APPLOCKER_FIXTURES") else { panic!("set STILL_APPLOCKER_FIXTURES") };
        let text = std::fs::read_to_string(path).unwrap();
        let rows: Vec<serde_json::Value> = serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap();
        let (mut hashes, mut publishers, mut catalog, mut failures) = (0, 0, 0, Vec::new());
        for row in &rows {
            let file = Path::new(row["path"].as_str().unwrap());
            match file_hash(file) {
                Ok(hash) => {
                    hashes += 1;
                    if hash.data != row["hash"].as_str().unwrap() || hash.length.to_string() != row["length"].as_str().unwrap() {
                        failures.push(format!("hash {} {} != {}", file.display(), hash.data, row["hash"]));
                    }
                }
                Err(e) => failures.push(format!("hash {} {e}", file.display())),
            }
            let usable = |key: &str| row[key].as_str().is_some_and(|v| !v.is_empty());
            let expected = row["publisher"].as_str().filter(|_| usable("product") && usable("binary"));
            match (publisher(file), expected) {
                (Some(found), Some(name)) => {
                    publishers += 1;
                    let expected = Publisher { name: name.into(), product: row["product"].as_str().unwrap().into(), binary: row["binary"].as_str().unwrap().into() };
                    if found != expected {
                        failures.push(format!("publisher {} {found:?} != {expected:?}", file.display()));
                    }
                }
                (None, Some(_)) => catalog += 1, // signed in a Windows catalog, not in the file
                (Some(found), None) => failures.push(format!("publisher {} found {found:?} where the cmdlets found none", file.display())),
                (None, None) => {}
            }
        }
        println!("{} files: {hashes} hashes compared, {publishers} publishers compared, {catalog} catalog-signed (no publisher rule), {} differences", rows.len(), failures.len());
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
