use std::{
    io::{BufRead, BufReader, Error, Write},
    sync::{Arc, RwLock},
};

use interprocess::local_socket::{
    ConnectOptions, GenericFilePath, GenericNamespaced, Listener, ListenerOptions, Name, NameType,
    Stream, ToFsName, ToNsName, traits::Listener as ListenerTrait,
};
use serde::{Deserialize, Serialize};

use crate::shared::{config::AppConfig, debugging::Debugger};

pub fn get_socket_name<'a>() -> Result<Name<'a>, Error> {
    let name = if GenericNamespaced::is_supported() {
        IPC_NAME.to_ns_name::<GenericNamespaced>()?
    } else {
        format!("/tmp/{IPC_NAME}").to_fs_name::<GenericFilePath>()?
    };

    Ok(name)
}

const IPC_NAME: &'static str = "guardos.sock";

#[derive(Deserialize, Serialize)]
pub enum Request {
    GetAppConfig,
    UpdateAppConfig(AppConfig),
    GetLogs,
    GetFlags,
    Empty,
}

impl Default for Request {
    fn default() -> Self {
        Self::Empty
    }
}

#[derive(Serialize, Deserialize)]
pub struct Response<T> {
    pub success: bool,
    pub data: Option<T>,
}

pub struct IpcListener {
    pub listener: Listener,
}

pub struct Ipcstream {
    pub stream: Stream,
}

fn construct_res<'a, T: Deserialize<'a> + Serialize>(data: T) -> Response<T> {
    let res: Response<T> = Response {
        success: true,
        data: Some(data),
    };
    res
}

impl IpcListener {
    pub fn connect() -> Result<Self, Error> {
        let name = get_socket_name()?;
        let listener = ListenerOptions::new().name(name).create_sync()?;

        Ok(IpcListener { listener })
    }

    pub fn estblish_comm(
        &mut self,
        debugger: Arc<RwLock<Debugger>>,
        configs: Arc<RwLock<AppConfig>>,
    ) {
        let mut buffer = String::new();

        if let Ok(mut stream) = self.listener.accept() {
            loop {
                buffer.clear();
                let mut req = Request::default();
                let mut rdr = BufReader::new(&stream);
                if let Ok(byte) = rdr.read_line(&mut buffer) {
                    if byte == 0 {
                        break;
                    }
                    if let Ok(parsed) = serde_json::from_str::<Request>(&buffer.as_str()) {
                        req = parsed
                    }
                }

                let res;
                let default_success = String::from("{\"success\": true, \"data\": null}");
                let default_failed = String::from("{\"success\": false, \"data\": null}");
                match req {
                    Request::Empty => res = default_failed.clone(),
                    Request::UpdateAppConfig(config) => {
                        if let Ok(mut cf) = configs.write()
                            && config.validate()
                        {
                            *cf = config;
                            let _ = cf.save();
                            res = default_success.clone();
                        } else {
                            res = default_failed.clone();
                        }
                    }
                    Request::GetAppConfig => {
                        if let Ok(cf) = configs.read()
                            && let Ok(str) = serde_json::to_string(&construct_res(cf.clone()))
                        {
                            res = str;
                        } else {
                            res = default_failed.clone()
                        }
                    }
                    Request::GetFlags => {
                        if let Ok(db) = debugger.read()
                            && let Ok(str) = serde_json::to_string(&construct_res(db.flags.clone()))
                        {
                            res = str;
                        } else {
                            res = default_failed.to_string()
                        }
                    }
                    Request::GetLogs => {
                        if let Ok(db) = debugger.read()
                            && let Ok(str) = serde_json::to_string(&construct_res(db.logs.clone()))
                        {
                            res = str;
                        } else {
                            res = default_failed.clone();
                        }
                    }
                }

                if let Ok(_) = stream.write_all(append_new_line(res).as_bytes()) {
                    let _ = stream.flush();
                }
            }
        }
    }
}

fn append_new_line(str: String) -> String {
    str + "\n"
}

impl Ipcstream {
    pub fn connect() -> Result<Self, Error> {
        let name = get_socket_name()?;
        let stream = ConnectOptions::new().name(name).connect_sync()?;

        Ok(Ipcstream { stream })
    }

    pub fn make_req<'a, T: Deserialize<'a>>(
        &mut self,
        req: Request,
        buf_str: &'a mut String,
    ) -> Response<T> {
        if let Ok(req_str) = serde_json::to_string(&req)
            && let Ok(_) = self.stream.write_all(append_new_line(req_str).as_bytes())
            && let Ok(_) = self.stream.flush()
        {
            let mut buf = String::new();
            let mut rdr = BufReader::new(&self.stream);
            let _ = rdr.read_line(&mut buf);
            *buf_str = buf.clone();

            if let Ok(res) = serde_json::from_str::<Response<T>>(buf_str) {
                return res;
            }
        };

        return Response {
            success: false,
            data: None,
        };
    }
}
