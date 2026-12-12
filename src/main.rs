#[cfg(target_os="windows")]
pub mod windows;

// #[cfg(target_os = "linux")]
pub mod linux;

pub mod shared;

#[tokio::main]
async fn main(){
    #[cfg(target_os = "windows")]
    windows::windows_main().await;

    #[cfg(target_os = "linux")]
    linux::linux_main().await;
}
