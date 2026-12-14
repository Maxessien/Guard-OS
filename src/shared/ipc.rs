use std::io::Error;

use interprocess::local_socket::{
    ConnectOptions, GenericFilePath, GenericNamespaced, Listener, ListenerOptions, Name, NameType,
    Stream, ToFsName, ToNsName,
};

pub fn get_socket_name<'a>() -> Result<Name<'a>, Error> {
    let name = if GenericNamespaced::is_supported() {
        IPC_NAME.to_ns_name::<GenericNamespaced>()?
    } else {
        format!("/tmp/{IPC_NAME}").to_fs_name::<GenericFilePath>()?
    };

    Ok(name)
}

const IPC_NAME: &'static str = "guardos.sock";

pub struct IpcListener {
    pub listener: Listener,
}

pub struct Ipcstream {
    pub stream: Stream,
}

impl IpcListener {
    pub fn connect() -> Result<Self, Error> {
        let name = get_socket_name()?;
        let listener = ListenerOptions::new().name(name).create_sync()?;

        Ok(IpcListener { listener })
    }
}

impl Ipcstream {
    pub fn connect() -> Result<Self, Error> {
        let name = get_socket_name()?;
        let stream = ConnectOptions::new().name(name).connect_sync()?;

        Ok(Ipcstream { stream })
    }
}
