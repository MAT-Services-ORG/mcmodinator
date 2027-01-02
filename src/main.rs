// This project is an hanced Rust equivalent of https://github.com/T0RNATO/datapackmodinator/ script.
// Voir les information sur le fichier externe pour le tas d'amélioration et d'oublis restants.
use serde_json::json; 
// There was also Map in here, but considered as unsused.
use clap::Parser;
use colored::Colorize;

#[path = "lib.rs"] mod mcmodlib;
#[path = "doc.rs"] mod doc;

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

fn printmsg(msg: mcmodlib::ModinatorMessage) {
	println!(
		"{} {}",
		match msg.severity {
			mcmodlib::ModinatorSeverity::Done => 		"[DONE]".green(),
			mcmodlib::ModinatorSeverity::Info =>		"[INFO]".white(),
			mcmodlib::ModinatorSeverity::Warn =>		"[WARN]".yellow(),
			mcmodlib::ModinatorSeverity::Caution =>		"[CAUT]".bright_red(),
			mcmodlib::ModinatorSeverity::Error =>		"[ERR!]".red(),
			mcmodlib::ModinatorSeverity::Fatal =>		"[FATL]".black().on_red()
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
	let mmmdata = if args.legacy_parser {mcmodlib::plegacy::get()} else {mcmodlib::platest::get()}.map_err(|err| {
		println!("{} {err}", "[ERR!]".red());
		// TODO: Check for error type and trow `trydoc` if necessary.
		if err.kind == "InvalidPackMcmeta" {doc::trydoc("PACK")}
		err
	})?;

	for msg in mmmdata.messages {printmsg(msg);}
	let mut mod_info = mmmdata.data.unwrap();

	if !mod_info.icon.is_file() && !(mod_info.icon==std::path::PathBuf::new()) {
		if mod_info.icon.exists() {
			println!("{} \"{}\" is not a file. Considering \"\".", "[WARN]".yellow(), mod_info.icon.to_str().unwrap())
		} else {
			println!("{} \"{}\" does not exists. Considering \"\".", "[WARN]".yellow(), mod_info.icon.to_str().unwrap())
		}
	}

	if !matches!(args.mod_build.to_lowercase().as_str(), "false" | "f" | "no" | "n" | "none") {
		match mcmodlib::bmod::build(&mut mod_info, args.mod_build.to_lowercase().as_str(), &args.output_path) {
			Ok(result) => for msg in result {printmsg(msg)},
			Err(err) => println!("{} {err}", "[ERR!]".red())
		}
	}
	if !matches!(args.cpack_build.to_lowercase().as_str(), "false" | "f" | "no" | "n" | "none") {
		match mcmodlib::bcpack::build(&mut mod_info, args.cpack_build.to_lowercase().as_str(), &args.output_path) {
			Ok(result) => for msg in result {printmsg(msg)}
			Err(err) => println!("{} {err}", "[ERR!]".red())
		}
	}
	println!("{} Finished execution !", "[DONE]".green());
	Ok(())
}