use super::*;

pub fn get() -> Result<ModinatorResult<ModInfo>, ModinatorMessage>{
	let messages: Vec<ModinatorMessage> = vec![];

	let settings: toml::Table = toml::from_str(&fs::read_to_string("settings.toml").map_err(|err| {
		let message = if err.kind() == io::ErrorKind::NotFound {
			"\"settings.toml\" not found in project".to_string()
		} else {
			format!("Could not read settings.toml: {err}")
		};
		ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message}
	})?).map_err(|err| ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: err.to_string() })?;

	let info = settings["mod_info"]
		.as_table()
		.ok_or_else(|| ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "cannot parse [mod_info] in settings.toml".to_string()})?; 
	let paths: serde_json::Value = json!({
		"assets": settings["paths"]["assets"],
		"data": settings["paths"]["data"],
		"icon": settings["paths"]["icon"]
	});

	// Check for missing keys
	for key in [
		"id",
		"version",
		"display_name",
		"description",
		"authors",
		"license",
		"forge_version"
	] {
		if !info.contains_key(key) {
			return Err(ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "missing required key in settings".to_string()});
		};
	};

	Ok(ModinatorResult {
		data: Some(ModInfo {
			id: info["id"].as_str()
				.ok_or_else(|| ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "id must be a string".to_string() })?
				.to_owned(), 
			version: info["version"]
				.as_str()
				.ok_or_else(|| ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "version must be a string or integer".to_string()})?
				.to_string(), 
			display_name: info["display_name"]
				.as_str()
				.ok_or_else(|| ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "display_name must be a string".to_string()})?
				.to_string(), 
			description: info["description"]
				.as_str()
				.ok_or_else(|| ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "description must be a string".to_string()})?
				.to_string(), 
			license: info["license"]
				.as_str()
				.ok_or_else(|| ModinatorMessage { severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "license must be a string".to_string()})?
				.to_string(),
			forge_version: match &info["forge_version"] {
				toml::Value::String(value) => value.clone(),
				toml::Value::Integer(value) => value.to_string(),
				_ => return Err(ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "forge_version must be a string or integer".to_string()})
			},
			neoforge_version: match info.get("neoforge_version") {
				Some(toml::Value::String(value)) => value.clone(),
				Some(toml::Value::Integer(value)) => value.to_string(),
				None => String::new(),
				_ => return Err(ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "neoforge_version must be a string or integer".to_string()})
			},
			authors: info["authors"]
				.as_array()
				.ok_or_else(|| ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "authors must be an array".to_string()})?
				.iter()
				.map(|author| 
					author
						.as_str()
						.ok_or_else(|| ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "not a string in authors = [String]".to_string()})
					.map(str::to_owned)
				)
				.collect::<Result<Vec<_>, ModinatorMessage>>()?,
			icon: PathBuf::from(paths["icon"].as_str()
				.ok_or_else(|| ModinatorMessage {severity: ModinatorSeverity::Fatal, kind: "InvalidSettingsToml".to_string(), message: "settings.toml: paths.icon must be a string".to_string()})?),
			paths,
			dependency: json!({}) // They will no longer be updated.
		}),
		messages
	})
}