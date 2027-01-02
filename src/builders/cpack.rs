use super::*;

pub fn build(mod_info: &mut ModInfo, pack_build: &str, output_path: &String) -> Result<Vec<ModinatorMessage>, Box<dyn std::error::Error>> {
	let mut messages: Vec<ModinatorMessage> = vec![];
	
	messages.push(ModinatorMessage { severity: ModinatorSeverity::Info, kind: String::new(), message: "building KL ContentPack".to_string() });
	let packfilename = match pack_build {
		"true" | "t" | "yes" | "y" => format!("{output_path}/{}-cpack.zip", mod_info.id),
		_ => format!("{output_path}/{pack_build}")
	};
	let mut zip = ZipWriter::new(
		File::create(&packfilename).map_err(|error| {
			io::Error::new(error.kind(), error)
		})?
	);

	
	import_folder(mod_info.paths.get("data"), &mut zip, "Datapack Files", "data", &mut messages)?; // Data
	import_folder(mod_info.paths.get("assets"), &mut zip, "Resourcepack Files", "assets", &mut messages)?; // Assets

	if !mod_info.paths["kubeloader"].is_null() { 
		import_folder(mod_info.paths["kubeloader"].get("server-js"), &mut zip, "Server Scripts", "server_scripts", &mut messages)?; // server-js
		import_folder(mod_info.paths["kubeloader"].get("client-js"), &mut zip, "Client Scripts", "client_scripts", &mut messages)?; // client-js
		import_folder(mod_info.paths["kubeloader"].get("startup-js"), &mut zip, "Startup Scripts", "startup_scripts", &mut messages)?; // startup-js
		// KUBELOADER metadatas. (Check https://github.com/WhiseNT/kubeloader_wiki-en/wiki/Content-Packs )

		let mut dependencies = Vec::new();
		for dependancy in mod_info.dependency.as_object().unwrap_or(
			json!({}).as_object().unwrap()
		).keys() {
			dependencies.push(json!({
				"type": mod_info.dependency[dependancy]["forge"]["type"],
				"id": dependancy,
				"versionRange": mod_info.dependency[dependancy]["forge"]["versionRange"]

			}));
		};

		zip.start_file("contentpacks.json", SimpleFileOptions::default())?;
		zip.write_all(
			serde_json::to_string(&json!({
				"id": mod_info.id,
				"version": mod_info.version,
				"name": mod_info.display_name,
				"description": mod_info.description,
				"authors": mod_info.authors,
				"license": mod_info.license,
				"dependencies": dependencies
			}))?
			.as_bytes()
		)?;
		mod_info.dependency["kubeloader"]["forge"]["versionRange"] = "".into(); 
	};

	match zip.finish() {
		Ok(_) => {
			messages.push(ModinatorMessage { severity: ModinatorSeverity::Done, kind: String::new(), message: format!("cpack created at {packfilename}") });
			Ok(())
		},
		Err(error) => Err(error)
	}?;

	Ok(messages)
}