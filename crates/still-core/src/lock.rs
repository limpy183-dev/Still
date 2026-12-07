//! The password lock: a password someone else keeps for you. While it is set, ending a session early, loosening daily
//! limits and removing protection need it (or its recovery code). Still Guard keeps it in `state.json`, where the app
//! can't change it; preview mode keeps it in memory.
use crate::websites;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use windows::Win32::Security::Cryptography::{BCRYPT_HMAC_SHA256_ALG_HANDLE, BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptDeriveKeyPBKDF2, BCryptGenRandom};

/// "I don't have the password" lifts the lock after this long, so nobody is ever locked out for good.
pub const RESET_WAIT_MS: i64 = 24 * 60 * 60 * 1000;
const TRIES: u32 = 5;
const TRY_AGAIN_MS: i64 = 5 * 60 * 1000;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Lock {
    // ponytail: the signed-in user can read state.json, so these hashes could be guessed offline; keep them in a
    // SYSTEM-only file if that ever matters.
    salt: String,
    password: String,
    code: String,
    /// When "I don't have the password" lifts the lock; 0 if nobody asked.
    pub reset_at: i64,
    /// The daily limits this lock holds.
    pub limits: Value,
}

/// Wrong guesses since the last right one (kept in memory).
#[derive(Default)]
pub struct Attempts {
    wrong: u32,
    until: i64,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    // Without Windows' random generator there is no safe salt or code to hand out.
    unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.ok().expect("Windows random numbers");
    bytes
}

fn derive(secret: &str, salt: &str) -> String {
    let mut key = [0u8; 32];
    unsafe { BCryptDeriveKeyPBKDF2(BCRYPT_HMAC_SHA256_ALG_HANDLE, Some(secret.as_bytes()), Some(salt.as_bytes()), 600_000, &mut key, 0) }.ok().expect("Windows password hashing");
    hex(&key)
}

/// A new recovery code, like `4F2A-91C0-7BDE`.
pub fn recovery_code() -> String {
    let text = hex(&random::<6>());
    format!("{}-{}-{}", &text[..4], &text[4..8], &text[8..])
}

/// A recovery code however it was typed: no dashes or spaces, any case.
fn plain(code: &str) -> String {
    code.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_uppercase()
}

impl Lock {
    pub fn new(password: &str, code: &str, limits: Value) -> Result<Lock, String> {
        if !(6..=128).contains(&password.chars().count()) {
            return Err("Choose a password of 6 to 128 characters.".into());
        }
        if plain(code).len() < 12 {
            return Err("Invalid recovery code.".into());
        }
        let salt = hex(&random::<16>());
        Ok(Lock { password: derive(password, &salt), code: derive(&plain(code), &salt), salt, reset_at: 0, limits })
    }

    /// Passes the password or the recovery code. Five wrong tries pause further ones.
    pub fn check(&self, input: Option<&str>, attempts: &mut Attempts, now: i64) -> Result<(), String> {
        let Some(input) = input.filter(|i| !i.is_empty() && i.len() <= 512) else { return Err("Enter the password.".into()) };
        if now < attempts.until {
            return Err("Too many wrong tries. Wait five minutes, then try again.".into());
        }
        if derive(input, &self.salt) == self.password || derive(&plain(input), &self.salt) == self.code {
            *attempts = Attempts::default();
            return Ok(());
        }
        attempts.wrong += 1;
        if attempts.wrong >= TRIES {
            *attempts = Attempts { wrong: 0, until: now + TRY_AGAIN_MS };
        }
        Err("That password isn’t right.".into())
    }

    /// What the app may see: never the hashes.
    pub fn summary(&self) -> Value {
        json!({ "resetAt": self.reset_at, "limits": self.limits })
    }
}

/// The lock requests, the same in Still Guard and in preview mode.
pub fn command(lock: &mut Option<Lock>, attempts: &mut Attempts, name: &str, password: Option<&str>, code: Option<&str>, limits: Option<&Value>, now: i64) -> Result<(), String> {
    match (name, lock.as_mut()) {
        ("setLock", None) => *lock = Some(Lock::new(password.unwrap_or(""), code.unwrap_or(""), websites::limits(limits))?),
        ("setLock", Some(_)) => return Err("A password is already set. Remove it first.".into()),
        // Tighter limits are always welcome; looser ones need the password.
        ("setLimits", Some(held)) => {
            let next = websites::limits(limits);
            if websites::strictest(&held.limits, &next) != next {
                held.check(password, attempts, now)?;
            }
            held.limits = next;
        }
        ("removeLock", Some(held)) => {
            held.check(password, attempts, now)?;
            *lock = None;
        }
        ("requestLockReset", Some(held)) => {
            if held.reset_at == 0 {
                held.reset_at = now + RESET_WAIT_MS;
            }
        }
        ("cancelLockReset", Some(held)) => held.reset_at = 0,
        ("setLimits" | "removeLock" | "cancelLockReset", None) => {}
        _ => return Err("No password is set.".into()),
    }
    Ok(())
}

/// Lifts a lock whose reset wait is over. True if it did.
pub fn expire(lock: &mut Option<Lock>, now: i64) -> bool {
    let over = lock.as_ref().is_some_and(|held| held.reset_at > 0 && now >= held.reset_at);
    if over {
        *lock = None;
    }
    over
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_password_or_recovery_code_is_needed_to_loosen_or_remove() {
        let (mut lock, mut attempts) = (None, Attempts::default());
        let limits = |minutes: i64| json!({ "sites": [{ "domain": "youtube.com", "minutes": minutes }] });
        let mut run = |lock: &mut Option<Lock>, name: &str, password: Option<&str>, minutes: i64, now: i64| command(lock, &mut attempts, name, password, Some("AB12-CD34-EF56"), Some(&limits(minutes)), now);

        assert!(run(&mut lock, "setLock", Some("short"), 30, 0).is_err() && lock.is_none());
        run(&mut lock, "setLock", Some("correct horse"), 30, 0).unwrap();
        assert!(run(&mut lock, "setLock", Some("another one"), 30, 0).is_err(), "a second password can't replace the first");
        let held = serde_json::to_string(&lock).unwrap();
        assert!(!held.contains("correct horse") && !held.contains("AB12"), "only hashes are saved");

        run(&mut lock, "setLimits", None, 10, 0).unwrap();
        assert_eq!(run(&mut lock, "setLimits", None, 60, 0).unwrap_err(), "Enter the password.");
        assert!(run(&mut lock, "setLimits", Some("wrong guess"), 60, 0).is_err());
        assert_eq!(lock.as_ref().unwrap().limits["sites"][0]["minutes"], 10);
        run(&mut lock, "setLimits", Some("correct horse"), 60, 0).unwrap();
        run(&mut lock, "setLimits", Some("ab12 cd34 ef56"), 90, 0).unwrap();

        for _ in 0..TRIES {
            assert!(run(&mut lock, "removeLock", Some("wrong guess"), 0, 1000).is_err());
        }
        assert!(run(&mut lock, "removeLock", Some("correct horse"), 0, 2000).unwrap_err().starts_with("Too many"));
        run(&mut lock, "removeLock", Some("correct horse"), 0, 1000 + TRY_AGAIN_MS).unwrap();
        assert!(lock.is_none());
    }

    #[test]
    fn a_forgotten_password_lifts_after_a_day_unless_cancelled() {
        let (mut lock, mut attempts) = (Some(Lock::default()), Attempts::default());
        let mut run = |lock: &mut Option<Lock>, name: &str, now: i64| command(lock, &mut attempts, name, None, None, None, now).unwrap();
        run(&mut lock, "requestLockReset", 100);
        run(&mut lock, "requestLockReset", 5000); // asking again doesn't restart the day
        assert!(!expire(&mut lock, 99 + RESET_WAIT_MS) && lock.is_some());
        run(&mut lock, "cancelLockReset", 6000);
        assert!(!expire(&mut lock, i64::MAX) && lock.is_some());
        run(&mut lock, "requestLockReset", 100);
        assert!(expire(&mut lock, 100 + RESET_WAIT_MS) && lock.is_none());
    }
}
