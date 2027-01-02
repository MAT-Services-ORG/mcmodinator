use serde_json::json; 
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;


#[path = "parsers/legacy.rs"] pub mod plegacy;
#[path = "parsers/latest.rs"] pub mod platest;
#[path = "builders/mod.rs"] pub mod bmod;
#[path = "builders/cpack.rs"] pub mod bcpack;

/// Result type used by MCModinator Core to propagate certain types of minor errors.<br>
/// `ModinatorResult<t>` have two fields:
/// - data: Option\<t\> (Used to share the output)
/// - messages: Vec\<ModinatorMessage\> (List of all errors messages with the [ModinatorMessage] type)
pub struct ModinatorResult<T> {
    pub data: Option<T>,
    pub messages: Vec<ModinatorMessage>
}

/// Error type used by MCModinator Core to manage errors of specific severity.<br>
/// `ModinatorMessage` have two fields:
/// - severity: ModinatorSerivity (Severity of the error, see [ModinatorSeverity] enum for more informations)
/// - kind: String (Error type)
/// - message: String (Error message)
#[derive(Debug)] pub struct ModinatorMessage {
    pub severity: ModinatorSeverity,
	pub kind: String,
    pub message: String
}
impl std::fmt::Display for ModinatorMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}
impl std::error::Error for ModinatorMessage {}

/// Enum used by [ModinatorMessage] to dispaly the importance of the error.
#[derive(Debug)] pub enum ModinatorSeverity {
	Done = -1,
    Info = 0,
    Warn = 1,
    Caution = 2,
    Error = 3,
    Fatal = 4
}

pub struct ModInfo {
	pub id: String,
	pub version: String,
	pub display_name: String,
	pub description: String,
	pub authors: Vec<String>,
	pub license: String,
	pub forge_version: String,
	pub neoforge_version: String,
	pub icon: PathBuf,
	pub paths: serde_json::Value,
	pub dependency: serde_json::Value
}

fn add_folder_to_zip(
	zip: &mut ZipWriter<File>,
	folder_path: &Path,
	arcname: &str,
) -> Result<usize, Box<dyn std::error::Error>> {
	let mut count = 0;

	for entry in fs::read_dir(folder_path).map_err(|error| {
		io::Error::new(error.kind(), error.to_string())
	})? {
		let path = entry?.path();

		if path.is_dir() {
			let relative = path.strip_prefix(folder_path)?;
			let sub_arcname = Path::new(arcname).join(relative);

			count += add_folder_to_zip(
				zip,
				&path,
				sub_arcname.to_str().unwrap(),
			)?;

		} else if path.is_file() {
			zip.start_file_from_path(Path::new(arcname).join(path.strip_prefix(folder_path)?), SimpleFileOptions::default())?;
			io::copy(&mut File::open(&path)?, zip)?;

			count += 1;
		}
	}

	Ok(count)
}

pub fn escape_toml_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());

    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => {
                use std::fmt::Write;
                write!(&mut escaped, "\\u{:04X}", ch as u32).unwrap();
            }
            ch => escaped.push(ch),
        }
    }

    escaped
}

pub fn json_to_toml(value: serde_json::Value) -> Result<String, Box<std::io::Error>> {
	let mut ctoml = String::new();
	if value.is_object() {
		for key in value.as_object().unwrap().keys() {
			ctoml.push_str(format!("{key}={}", value[key]).as_str());
			ctoml.push('\n');
		};
	} else {
		return Err(Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, "Value is not JSON.")))
	}
	Ok(ctoml)
}

pub fn import_folder(
	given_path: Option<&serde_json::value::Value>,
	zip: &mut ZipWriter<File>,
	output_name: &str,
	output_type: &str,
	messages: &mut Vec<ModinatorMessage>
) -> Result<(), Box<dyn std::error::Error>> {
	if let Some(path) = given_path.and_then(|x| x.as_str()) && !path.is_empty() {
		match add_folder_to_zip(
			zip,
			Path::new(path),
			output_type,
		) {
			Ok(count) => {
				messages.push(ModinatorMessage { severity: ModinatorSeverity::Info, kind: String::new(), message: format!("added {count} {output_name}")});
			}
			Err(error) => {
				if error
					.downcast_ref::<io::Error>()
					.is_some_and(|e| e.kind() == io::ErrorKind::NotFound)
				{
					messages.push(ModinatorMessage {severity: ModinatorSeverity::Warn, kind: "WarnNotFound".to_string(), message: format!("{output_name} not found at provided path")});
					return Ok(());
				} else {
					return Err(error);
				}
			}
		}
	}
	Ok(())
}

