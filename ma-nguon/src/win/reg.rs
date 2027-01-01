//! Đọc và ghi Registry, chỉ trong phần của người dùng hiện tại (HKEY_CURRENT_USER).

use super::wide;
use std::ffi::c_void;
use std::io;
use std::ptr::null_mut;
use windows_sys::Win32::System::Registry::*;

pub fn dword(key: &str, name: &str) -> Option<u32> {
    let (mut v, mut size) = (0u32, 4u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut v as *mut u32 as *mut c_void, &mut size) };
    (r == 0).then_some(v)
}

pub fn exists(key: &str, name: &str) -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), RRF_RT_ANY, null_mut(), null_mut(), null_mut()) == 0 }
}

pub fn set_text(key: &str, name: &str, value: &str) -> io::Result<()> {
    let v = wide(value);
    set(key, name, REG_SZ, v.as_ptr() as *const c_void, v.len() * 2)
}

pub fn set_dword(key: &str, name: &str, value: u32) -> io::Result<()> {
    set(key, name, REG_DWORD, &value as *const u32 as *const c_void, 4)
}

fn set(key: &str, name: &str, kind: u32, data: *const c_void, size: usize) -> io::Result<()> {
    done(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr(), kind, data, size as u32) })
}

/// Xóa một giá trị; không có sẵn cũng coi như xong.
pub fn remove(key: &str, name: &str) -> io::Result<()> {
    missing_ok(unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr()) })
}

/// Xóa cả khóa và mọi thứ bên trong.
pub fn remove_key(key: &str) -> io::Result<()> {
    let key = wide(key);
    missing_ok(unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key.as_ptr()) })?;
    missing_ok(unsafe { RegDeleteKeyExW(HKEY_CURRENT_USER, key.as_ptr(), 0, 0) })
}

fn done(code: u32) -> io::Result<()> {
    if code == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(code as i32)) }
}
fn missing_ok(code: u32) -> io::Result<()> {
    const NOT_FOUND: u32 = 2;
    done(if code == NOT_FOUND { 0 } else { code })
}

