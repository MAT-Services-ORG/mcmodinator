// This project is an hanced Rust equivalent of https://github.com/T0RNATO/datapackmodinator/ script.
// Voir les information sur le fichier externe pour le tas d'amélioration et d'oublis restants.
use serde_json::json; 
// There was also Map in here, but considered as unsused.
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;
use clap::Parser;
use colored::Colorize;
use std::path::PathBuf;

#[path = "parsers/legacy.rs"] mod plegacy;
#[path = "parsers/latest.rs"] mod platest;
#[path = "builders/mod.rs"] mod bmod;
#[path = "builders/cpack.rs"] mod bcpack;
#[path = "doc.rs"] mod doc;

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


#[derive(Parser)] #[command(name = "MAT Modinator", version = env!("CARGO_PKG_VERSION"), about = "MAT Modinator\nCreate a mod using DATA, ASSETS and KubeJS standrad folders.", long_about = None)] struct Args {
	// Start defining the CLI auto parser using CLAP. For more information: https://crates.io/crates/clap

	/// Define project path
	#[arg(short, long, default_value_t = ".".to_string(), value_name = "FOLDER", help_heading = "Project Options")]
	project_path: String,

	/// Define output folder
	#[arg(short, long, default_value_t = ".".to_string(), value_name = "FOLDER", help_heading = "Project Options")]
	output_path: String,

	/// Set Mod output [default: <ID>-mod.jar]
	#[arg(short, long, default_value_t = "True".to_string(), hide_default_value = true, value_name = "BOOL or FILENAME", help_heading = "Build Options")]
	mod_build: String,

	/// Set ContentPack output [default: False (Set to "<ID>-CPack.jar" if True.)]
	#[arg(short, long, default_value_t = "False".to_string(), hide_default_value = true, value_name = "BOOL or FILENAME", help_heading = "Build Options")]
	cpack_build: String,

	/// Uses legacy parsing system (Check https://github.com/T0RNATO/datapackmodinator/ for information)
	#[arg(short, long)]
	legacy_parser: bool,

	/// Print documentation
	#[arg(short, long, num_args = 0..=1, default_missing_value = "MAIN", hide_default_value = true, value_name = "TOPIC")]
	doc: Option<String>
}

pub struct ModInfo {
	id: String,
	version: String,
	display_name: String,
	description: String,
	authors: Vec<String>,
	license: String,
	forge_version: String,
	neoforge_version: String,
	icon: PathBuf,
	paths: serde_json::Value,
	dependency: serde_json::Value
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
					println!("{}", format!("[ERROR] {error}").red());
					return Err(error);
				}
			}
		}
	}
	Ok(())
}


fn printmsg(msg: ModinatorMessage) {
	println!(
		"{} {}",
		match msg.severity {
			ModinatorSeverity::Done => 		"[DONE]".green(),
			ModinatorSeverity::Info =>		"[INFO]".white(),
			ModinatorSeverity::Warn =>		"[WARN]".yellow(),
			ModinatorSeverity::Caution =>	"[CAUT]".bright_red(),
			ModinatorSeverity::Error =>		"[ERR!]".red(),
			ModinatorSeverity::Fatal =>		"[FATL]".black().on_red()
		},
		msg.message
	);
	if msg.kind == "WarnNotFound" {doc::trydoc("CLI")};
	if msg.kind == "UnconventionnalModfileForge" {println!("{}  for more information, go to: https://docs.minecraftforge.net/en/latest/gettingstarted/modfiles/", "[HELP]".blue())}
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
	// Parsing arguments
	let args: Args = Args::parse();
	match args.doc.as_deref() {
		None => {}
		Some("MAIN") => {doc::doc("MAIN"); return Ok(())}
		Some(topic) => {doc::doc(topic.to_ascii_uppercase().as_str()); return Ok(())}
	}

	// Summurizing and applying values
	println!("MAT Modinator\nModinator status:\n  Project path: {}\n  Input path: {}", args.project_path, args.output_path);
	std::env::set_current_dir(args.project_path)?;

	//let mmmdata: ModinatorResult<ModInfo> = ModinatorResult { data: Some(if args.legacy_parser {plegacy::get()} else {platest::get()}?), messages: vec![] }; // TODO: 
	let mmmdata = if args.legacy_parser {plegacy::get()} else {platest::get()}.map_err(|err| {
		println!("{} {err}", "[ERR!]".red());
		// TODO: Check for error type and trow `trydoc` if necessary.
		if err.kind == "InvalidPackMcmeta" {doc::trydoc("PACK")}
		err
	})?;

	for msg in mmmdata.messages {printmsg(msg);}
	let mut mod_info = mmmdata.data.unwrap();

	if !mod_info.icon.is_file() && !(mod_info.icon==PathBuf::new()) {
		if mod_info.icon.exists() {
			println!("{} \"{}\" is not a file. Considering \"\".", "[WARN]".yellow(), mod_info.icon.to_str().unwrap())
		} else {
			println!("{} \"{}\" does not exists. Considering \"\".", "[WARN]".yellow(), mod_info.icon.to_str().unwrap())
		}
	}

	if !matches!(args.mod_build.to_lowercase().as_str(), "false" | "f" | "no" | "n" | "none") {
		match bmod::build(&mut mod_info, args.mod_build.to_lowercase().as_str(), &args.output_path) {
			Ok(result) => for msg in result {printmsg(msg)},
			Err(err) => println!("{} {err}", "[ERR!]".red())
		}
	}
	if !matches!(args.cpack_build.to_lowercase().as_str(), "false" | "f" | "no" | "n" | "none") {
		match bcpack::build(&mut mod_info, args.cpack_build.to_lowercase().as_str(), &args.output_path) {
			Ok(result) => for msg in result {printmsg(msg)}
			Err(err) => println!("{} {err}", "[ERR!]".red())
		}
	}
	println!("{} Finished execution !", "[DONE]".green());
	Ok(())
}