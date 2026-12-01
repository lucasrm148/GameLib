pub mod extensions;
pub mod steam;

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub type NativeOsAdapter = linux::LinuxOsAdapter;

#[cfg(target_os = "windows")]
pub type NativeOsAdapter = windows::WindowsOsAdapter;
