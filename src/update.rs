use std::ffi::c_void;
use std::io;
use std::ptr::{null, null_mut};

use serde::Deserialize;
use windows_sys::Win32::Networking::WinHttp::{
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpReadData,
    WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
};
use windows_sys::Win32::UI::Shell::FOLDERID_Windows;

use crate::launch::Launch;
use crate::win::{self, wide};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const SERVER: &str = "api.github.com";
const LATEST_RELEASE: &str = "/repos/Twinyao/swatter/releases/latest";
const DOWNLOAD_PAGE: &str = "https://github.com/Twinyao/swatter/releases/latest";
const TIMEOUT_MS: i32 = 10_000;
const CHUNK_SIZE: usize = 8 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

struct Internet(*mut c_void);

impl Internet {
    fn new(handle: *mut c_void) -> io::Result<Self> {
        win::check_handle(handle).map(Self)
    }
}

impl Drop for Internet {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

pub fn find_newer_version() -> io::Result<Option<String>> {
    let release: Release = serde_json::from_slice(&download_release()?)?;
    newer_version(VERSION, &release.tag_name)
}

pub fn open_download_page() -> io::Result<()> {
    let program = win::known_folder(&FOLDERID_Windows)?.join("explorer.exe");
    let command_line = format!("\"{}\" \"{DOWNLOAD_PAGE}\"", program.display());
    Launch {
        program,
        command_line: Some(command_line),
        is_elevated: false,
    }
    .start()
}

fn newer_version(current: &str, tag: &str) -> io::Result<Option<String>> {
    let latest = tag.strip_prefix('v').unwrap_or(tag);
    let is_newer = parse(latest)? > parse(current)?;
    Ok(is_newer.then(|| latest.to_owned()))
}

fn parse(version: &str) -> io::Result<[u32; 3]> {
    let parts: Option<Vec<u32>> = version.split('.').map(|part| part.parse().ok()).collect();
    parts
        .and_then(|parts| parts.try_into().ok())
        .ok_or_else(|| io::ErrorKind::InvalidData.into())
}

fn download_release() -> io::Result<Vec<u8>> {
    let user_agent = wide(format!("Swatter/{VERSION}"));
    let server = wide(SERVER);
    let path = wide(LATEST_RELEASE);
    let session = Internet::new(unsafe {
        WinHttpOpen(
            user_agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        )
    })?;
    win::check(unsafe {
        WinHttpSetTimeouts(session.0, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS)
    })?;
    let connection = Internet::new(unsafe {
        WinHttpConnect(session.0, server.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0)
    })?;
    let request = Internet::new(unsafe {
        WinHttpOpenRequest(
            connection.0,
            null(),
            path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        )
    })?;
    win::check(unsafe { WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) })?;
    win::check(unsafe { WinHttpReceiveResponse(request.0, null_mut()) })?;
    read(&request)
}

fn read(request: &Internet) -> io::Result<Vec<u8>> {
    let mut answer = Vec::new();
    let mut chunk = [0; CHUNK_SIZE];
    loop {
        let mut length = 0;
        win::check(unsafe {
            WinHttpReadData(
                request.0,
                chunk.as_mut_ptr().cast(),
                CHUNK_SIZE as u32,
                &raw mut length,
            )
        })?;
        if length == 0 {
            return Ok(answer);
        }
        answer.extend_from_slice(&chunk[..length as usize]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_only_a_newer_version() {
        let newer = |current, tag| newer_version(current, tag).unwrap();
        assert_eq!(newer("0.1.1", "v0.1.2").as_deref(), Some("0.1.2"));
        assert_eq!(newer("0.1.9", "v0.1.10").as_deref(), Some("0.1.10"));
        assert_eq!(newer("0.9.9", "1.0.0").as_deref(), Some("1.0.0"));
        assert_eq!(newer("0.1.1", "v0.1.1"), None);
        assert_eq!(newer("0.1.1", "v0.1.0"), None);
    }

    #[test]
    fn rejects_a_tag_that_is_not_a_version() {
        for tag in [
            "",
            "v",
            "latest",
            "v1",
            "v1.2",
            "v1.2.3.4",
            "v1.2.x",
            "v1.2.3-beta",
        ] {
            assert!(newer_version("0.1.1", tag).is_err(), "{tag}");
        }
    }

    #[test]
    fn own_version_is_readable() {
        assert!(parse(VERSION).is_ok());
    }
}
