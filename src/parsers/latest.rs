use crate::{ModinatorSeverity::Warn, *};

pub fn get() -> Result<ModinatorResult<ModInfo>, ModinatorMessage> {
	let mut messages: Vec<ModinatorMessage> = vec![];
	
	let settings: serde_json::Value = serde_json::from_str(
		&fs::read_to_string("pack.mcmeta").map_err(|err| ModinatorMessage { 
			severity: ModinatorSeverity::Fatal, 
			kind: "NoPackMcmetaAccess".to_string(), 
			message: err.to_string()
		})? 
	).map_err(|err| ModinatorMessage {
		severity: ModinatorSeverity::Fatal,
		kind: "InvalidPackMcmeta".to_string(),
		message: err.to_string()
	})?;

	for key in [
		"id",
		"display_name",
		"mod_version",
		"authors",
		"license"
	] { if settings["modinator"][key].is_null() { return Err( ModinatorMessage { 
		severity: ModinatorSeverity::Fatal, 
		kind: "InvalidPackMcmeta".to_string(), 
		message: format!("Missing required key in modinator: {key}")
	})}}

	Ok(ModinatorResult {
		data: Some(ModInfo {
			id: settings["modinator"]["id"]
				.as_str()
				.ok_or_else(|| ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: io::ErrorKind::InvalidData.to_string(), message: "\"id\" must be a string".to_string()})?
				.to_owned(),
			version: settings["modinator"]["mod_version"]
				.as_str()
				.ok_or_else(|| ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: io::ErrorKind::InvalidData.to_string(), message: "\"version\" must be a string".to_string()})?
				.to_owned(),
			display_name: settings["modinator"]["display_name"]
				.as_str()
				.ok_or_else(|| ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: io::ErrorKind::InvalidData.to_string(), message: "\"display_name\" must be a string".to_string()})?
				.to_owned(),
			description: if settings["pack"]["description"].is_null() {
					String::new()
				} else {
					settings["pack"]["description"]
						.as_str()
						.ok_or_else(|| {ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: io::ErrorKind::InvalidData.to_string(), message: "\"description\" must be a string".to_string()}})?
						.to_owned()
				},
			authors: settings["modinator"]["authors"]
				.as_array()
				.ok_or_else(|| {ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: io::ErrorKind::InvalidData.to_string(), message: "\"authors\" must be an array".to_string()}})?
				.iter()
				.map(|author| {
					author
						.as_str()
						.map(String::from)
						.ok_or_else(|| {ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: io::ErrorKind::InvalidData.to_string(), message: "each author in \"authors\" must be a string".to_string()}})
				})
				.collect::<Result<Vec<_>, _>>()?,
			license: settings["modinator"]["license"]
				.as_str()
				.ok_or_else(|| {ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: io::ErrorKind::InvalidData.to_string(), message: "\"license\" must be a string".to_string()}})?
				.to_owned(),
			forge_version: if !settings["modinator"]["forge_version"].is_null() {
				match &settings["modinator"]["forge_version"] {
					serde_json::Value::String(value) => value.clone(),
					serde_json::Value::Number(value) if value.is_i64() || value.is_u64() => value.to_string(),
					_ => return Err(ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: std::io::ErrorKind::InvalidData.to_string(), message: "\"forge_version\" must be a string or integer".to_string() })
				}
			} else {
				messages.push(ModinatorMessage {severity: ModinatorSeverity::Warn, kind: "MissingPackData".to_string(), message: "no \"forge_version\" specified in pack.mcmeta, considering \"\"".to_string()});
				String::new()
			},
			neoforge_version: if !settings["modinator"]["neoforge_version"].is_null() {
				match &settings["modinator"]["neoforge_version"] {
					serde_json::Value::String(value) => value.clone(),
					serde_json::Value::Number(value) if value.is_i64() || value.is_u64() => value.to_string(),
					_ => return Err(ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: std::io::ErrorKind::InvalidData.to_string(), message: "\"neoforge_version\" must be a string or integer".to_string()})
				}
			} else {
				messages.push(ModinatorMessage { severity: Warn, kind: "MissingPackData".to_string(), message: "no \"neoforge_version\" specified in pack.mcmeta, considering \"\"".to_string() });
				String::new()
			},
			icon: PathBuf::from(
				if settings["paths"]["icon"].is_null() {""} else {
					settings["paths"]["icon"]
						.as_str()
						.ok_or_else(|| ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: io::ErrorKind::InvalidData.to_string(), message: "pack.mcmeta: paths.icon must be a string".to_string() })?
					}
				),
			paths: settings["paths"].clone(),
			dependency: if settings["dependencies"].is_null() {json!({})} else {settings["dependencies"].clone()}
		}),
		messages
	})
		
	/* PathsSettings will return:
		assets = "assets/"
		data = "data/"
		icon = "icon.png"
	*/
}