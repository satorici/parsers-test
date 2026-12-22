//! Intentionally vulnerable code for the CodeQL Rust queries. Never run or deploy it.
//! All secrets, hosts and data are synthetic.

use std::{fs, ptr};

use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use md5::{Digest, Md5};
use regex::Regex;
use sqlx::{Connection, PgConnection};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Untrusted data: the remote source for the injection queries below.
fn remote_input() -> Result<String> {
    Ok(reqwest::blocking::get("https://example.com/input")?.text()?)
}

// rust/sql-injection
async fn sql_injection(name: String) -> Result<()> {
    let mut conn = PgConnection::connect("postgres://localhost/fixture").await?;
    let query = format!("SELECT * FROM people WHERE firstname='{name}'");
    sqlx::query(query.as_str()).fetch_all(&mut conn).await?;
    Ok(())
}

// rust/path-injection
fn path_injection(file_name: String) -> Result<String> {
    Ok(fs::read_to_string(file_name)?)
}

// rust/regex-injection
fn regex_injection(key: String) -> Result<bool> {
    let pattern = format!(r"^property:{key}=(.*)$");
    let re = Regex::new(&pattern)?;
    Ok(re.is_match("property:color=red"))
}

// rust/access-invalid-pointer
fn access_invalid_pointer() -> usize {
    let ptr = Box::into_raw(Box::new(String::from("fixture")));
    unsafe {
        ptr::drop_in_place(ptr);
        let dangling = &*ptr;
        dangling.len()
    }
}

// rust/hard-coded-cryptographic-value
fn hard_coded_key(plaintext: &[u8], nonce: &[u8; 12]) -> Vec<u8> {
    let key: [u8; 32] = [0; 32];
    let cipher = Aes256Gcm::new(&key.into());
    cipher
        .encrypt(Nonce::from_slice(nonce), plaintext)
        .unwrap_or_default()
}

// rust/non-https-url
fn non_https_url() -> Result<String> {
    let url = "http://example.com/sensitive-data";
    Ok(reqwest::blocking::get(url)?.text()?)
}

// rust/disabled-certificate-check
fn disabled_certificate_check() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .danger_accept_invalid_certs(true)
        .build()?)
}

// rust/cleartext-logging
fn cleartext_logging(password: &str) {
    log::info!("User password changed to {password}");
}

// rust/weak-sensitive-data-hashing
fn weak_password_hash(password: &str) -> Vec<u8> {
    Md5::digest(password).to_vec()
}

// rust/unused-variable
fn unused_variable() {
    let unused = 42;
}

fn main() -> Result<()> {
    let input = remote_input()?;
    let password = "synthetic-P@ssw0rd";

    tokio::runtime::Runtime::new()?.block_on(sql_injection(input.clone()))?;
    path_injection(input.clone())?;
    regex_injection(input.clone())?;
    access_invalid_pointer();
    hard_coded_key(input.as_bytes(), b"fixturenonce");
    non_https_url()?;
    disabled_certificate_check()?;
    cleartext_logging(password);
    weak_password_hash(password);
    unused_variable();
    Ok(())
}
