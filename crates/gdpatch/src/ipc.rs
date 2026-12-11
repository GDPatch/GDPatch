//! Handles sending messages between the Rust component and GDScript autoload.
use crate::{GDPatch, mods::ModInfo};
use color_eyre::eyre::bail;
use filesilly::Stream;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::{
    collections::VecDeque,
    io::{Cursor, Read, Seek, Write},
    path::PathBuf,
};

pub const IPC_FILENAME: &str = "gdpatch-ipc";

macro_rules! log {
    (target: $target:literal, $level:ident, $message:literal) => {
        use tracing::Level;
        match Level::from_str(&$level)? {
            Level::TRACE => tracing::trace!(target: $target, $message),
            Level::DEBUG => tracing::debug!(target: $target, $message),
            Level::INFO => tracing::info!(target: $target, $message),
            Level::WARN => tracing::warn!(target: $target, $message),
            Level::ERROR => tracing::error!(target: $target, $message),
        }
    };
}

#[derive(Serialize, Deserialize)]
pub struct Sequenced<T> {
    #[serde(default)]
    seq: usize,

    #[serde(flatten)]
    data: T,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
pub enum IpcCommand {
    GetModList,
    GetRootDirectory,
    GetModDirectory {
        mod_id: String,
    },
    GetConfigOption {
        mod_id: String,
        section: String,
        option: String,
    },
    SetConfigOption {
        mod_id: String,
        section: String,
        option: String,
        value: Option<toml::Value>,
    },
    LogMessage {
        level: String,
        message: String,
    },
    LogError {
        function: String,
        file: String,
        line: i64,
        code: String,
        rationale: String,
        error_type: i64,
    },
}

#[derive(Serialize)]
#[serde(tag = "type")]
pub enum IpcResponse {
    ModList { value: Vec<ModInfo> },
    RootDirectory { value: PathBuf },
    ModDirectory { value: Option<PathBuf> },
    ConfigOption { value: Option<toml::Value> },
}

#[derive(Debug)]
pub struct IpcStream {
    queued_messages: VecDeque<Vec<u8>>,
    read_buffer: Option<Cursor<Vec<u8>>>,
    write_buffer: Cursor<Vec<u8>>,
}

impl IpcStream {
    pub fn new() -> Self {
        Self {
            queued_messages: VecDeque::new(),
            read_buffer: None,
            write_buffer: Cursor::new(Vec::new()),
        }
    }

    pub fn process_command(command: &IpcCommand) -> color_eyre::Result<Option<IpcResponse>> {
        match command {
            IpcCommand::GetModList => {
                let gdpatch = GDPatch::instance();
                let mods = gdpatch.mods.read();
                let mods = mods.as_ref().expect("mods should be initialized");
                let mod_infos = mods.0.values().map(|m| m.info.clone()).collect();
                Ok(Some(IpcResponse::ModList { value: mod_infos }))
            }
            IpcCommand::GetRootDirectory => {
                let gdpatch = GDPatch::instance();
                let root_directory = gdpatch.get_root_directory();
                Ok(Some(IpcResponse::RootDirectory {
                    value: root_directory,
                }))
            }
            IpcCommand::GetModDirectory { mod_id } => {
                let gdpatch = GDPatch::instance();
                let mod_directory = gdpatch.get_mod_directory(mod_id);
                Ok(Some(IpcResponse::ModDirectory {
                    value: mod_directory,
                }))
            }
            IpcCommand::GetConfigOption {
                mod_id,
                section,
                option,
            } => {
                let gdpatch = GDPatch::instance();
                let value = gdpatch.get_config_option(mod_id, section, option);
                Ok(Some(IpcResponse::ConfigOption { value }))
            }
            IpcCommand::SetConfigOption {
                mod_id,
                section,
                option,
                value,
            } => {
                let gdpatch = GDPatch::instance();
                gdpatch.set_config_option(mod_id, section, option, value.clone())?;
                Ok(None)
            }
            IpcCommand::LogMessage { level, message } => {
                let message = message.trim();
                log!(target: "godot", level, "{message}");
                Ok(None)
            }
            IpcCommand::LogError {
                function,
                file,
                line,
                code,
                rationale,
                error_type,
            } => {
                let rationale = rationale.trim();
                let error_type = match error_type {
                    0 => "error",
                    1 => "warning",
                    2 => "script",
                    3 => "shader",
                    ty => {
                        bail!("unknown error type: {ty}");
                    }
                };

                if error_type == "warning" {
                    tracing::warn!(target: "godot", error_type, function, file, line, code, "{rationale}");
                } else {
                    tracing::error!(target: "godot", error_type, function, file, line, code, "{rationale}");
                }
                Ok(None)
            }
        }
    }

    #[cfg(feature = "dotnet")]
    pub unsafe extern "C" fn process_for_dotnet(
        str: *mut gdpatch_dotnet::interface::GDPatchDotnetString,
    ) -> *mut gdpatch_dotnet::interface::GDPatchDotnetString {
        let command = unsafe { str.as_ref_unchecked() };
        let command = match serde_json::from_str::<IpcCommand>(command.as_str()) {
            Ok(command) => command,
            Err(err) => {
                tracing::error!(%err, "failed to parse dotnet command");
                return std::ptr::null_mut();
            }
        };

        let response = match Self::process_command(&command) {
            Ok(response) => response,
            Err(err) => {
                tracing::error!(%err, "failed to process dotnet command");
                return std::ptr::null_mut();
            }
        };
        let Some(response) = response else {
            return std::ptr::null_mut();
        };

        let response = match serde_json::to_string(&response) {
            Ok(response) => response,
            Err(err) => {
                tracing::error!(%err, "failed to serialize dotnet response");
                return std::ptr::null_mut();
            }
        };

        let str = gdpatch_dotnet::interface::GDPatchDotnetString::from(response);
        Box::leak(Box::new(str))
    }

    fn process_line(&mut self, str: &str) -> color_eyre::Result<()> {
        let command: Sequenced<IpcCommand> = serde_json::from_str(str)?;
        let seq = command.seq;

        if let Some(response) = Self::process_command(&command.data)? {
            let response = Sequenced::<IpcResponse> {
                seq,
                data: response,
            };

            let mut str = serde_json::to_vec(&response)?;
            str.push(b'\n');
            self.queued_messages.push_back(str);
        }

        Ok(())
    }
}

impl Read for IpcStream {
    // this is some ass
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.read_buffer.is_none()
            && let Some(bytes) = self.queued_messages.pop_front()
        {
            let cursor = Cursor::new(bytes);
            self.read_buffer = Some(cursor);
        }

        let cursor = match &mut self.read_buffer {
            Some(cursor) => cursor,
            None => return Ok(0),
        };

        let res = cursor.read(buf);
        if cursor.position() == cursor.stream_len()? {
            self.read_buffer = None;
        }

        res
    }
}

impl Write for IpcStream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let res = self.write_buffer.write(buf);

        let buffer = self.write_buffer.get_ref();
        if let Ok(str) = str::from_utf8(buffer)
            && let Some(pos) = str.find('\n')
        {
            let line = &str[..pos];

            // Godot's JSON stringification misses some spec-required escaping, so check before
            // passing to Serde; see: https://github.com/godotengine/godot/issues/109482
            let invalids = line.match_indices(
                |character| matches!(character, '\u{00}'..='\u{1F}' | '\u{7F}'..='\u{9F}'),
            );

            let mut line = line.to_owned();

            for (index, invalid) in invalids.rev() {
                // `matches!(...)` above is restricted to single-byte characters.
                let byte = invalid.as_bytes()[0];
                line.replace_range(index..(index + invalid.len()), &format!("\\u{byte:04x}"));
            }

            if !line.is_empty()
                && let Err(err) = self.process_line(&line)
            {
                tracing::error!(err = %err, line, "failed to process ipc command");
            }

            self.write_buffer = Cursor::new(Vec::new());
        }

        res
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Seek for IpcStream {
    fn seek(&mut self, _pos: std::io::SeekFrom) -> std::io::Result<u64> {
        Ok(0)
    }
}

impl Stream for IpcStream {}
