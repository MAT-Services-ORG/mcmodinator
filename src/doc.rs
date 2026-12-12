use crate::*;

fn important(message: &str) -> String {format!("{}{message}\n","▐ Important\n▐ ".purple())}

fn codeblock(code: &[&str]) -> String {
	let mut value=String::new();
	for line in code {
		value=format!("{value}\n{} {line}", " ".on_bright_blue())
	};
	value
}

pub fn doc(topic: &str) {
	println!("MAT Modinator Documentation\nCreate a mod using DATA, ASSETS and KubeJS standrad folders.\n");
	// Topics are in JSON.
	let topics = json!({
		"MAIN": [
			"Default topic",
			format!("{} [OPTIONS]\n{} [TOPIC]\n{}\n\nFor CLI usage help, try '{}'.\n", 
				format!("{} modinator", "Usage:".underline()).bold(),
				"       modinator --doc".bold(),
				"       modinator --doc LIST".bold(),
				"--help".bold()
			)
		],
		"LIST": [
			"Shows a list of all topics",
			format!("{}", "List of topics:".underline().bold())
		],
		"LINK": [
			"Shows useful links",
			"\
Useful links:
  - GitHub      : https://github.com/MAT-Services-ORG/mcmodinator
  - Updates     : https://github.com/MAT-Services-ORG/mcmodinator/releases
  - ContentPacks: https://github.com/WhiseNT/kubeloader_wiki-en/wiki/Content-Packs
  - Maven Vers  : https://maven.apache.org/enforcer/enforcer-rules/versionRanges.html
  - Fabric Vers : https://docs.fabricmc.net/develop/loader/fabric-mod-json#dependency-resolution
  - Forge Files : https://docs.minecraftforge.net/en/latest/gettingstarted/modfiles/"
		],
		"CONF": [
			"Shows information about the PACK.MCMETA file structure",
			format!(
				"\
On the new version, configuring the mod is made directly via the pack.mcmeta JSON file:
{}{}
Here:
- pack: Represents the official Minecraft pack metadatas. The PACK.MCMETA is made to permet compatibility with vanilla datapacks and ressourcepacks. Only the field \"description\" is used by the modinator.
- modinator: MCModinator-specific metadatas.
  - id: The generated mod ID, useful to manage mods for the modloaders
  - display_name: The displayed named in the mod menu.
  - mod_version: The version of the mod.
  - authors: A list of all authors that participed in the creation of the mod.
  - license: The mod license.
  - forge_version and neoforge_version: Version of Forge/Neoforge needed by the mod to work correctly. For more information, check the [Maven Versioning wiki page](https://maven.apache.org/enforcer/enforcer-rules/versionRanges.html).
- paths: Section for paths to specific configurations. Optionnal.
- dependencies: List of dependencies to add to the mod. Check [Forge](https://docs.minecraftforge.net/en/latest/gettingstarted/modfiles/) and [Fabric](https://docs.fabricmc.net/develop/loader/fabric-mod-json#dependency-resolution) wikis for definitions and versioning.",
				important("Comments aren't supported, remove them before running the modinator."),
				codeblock(&[
"{",
"	\"pack\": {",
"		\"description\": \"My custom pack\"",
"		\"pack_format\": 121,",
"		\"supported_formats\": {",
"			\"min_inclusive\": 4,",
"			\"max_inclusive\": 121",
"		}",
"	},",
"	\"modinator\": {",
"		\"id\": \"mymod\",",
"		\"display_name\": \"My Mod\",",
"		\"mod_version\": \"1.0.0\",",
"		\"authors\": [\"Myself\"],",
"		\"license\": \"MIT\",",
"		\"forge_version\": \"[1,)\",",
"		\"neoforge_version\": \"[1,)\"",
"	},",
"	\"paths\": {",
"		\"icon\": \"./icon.png\",",
"		\"assets\": \"./assets/\",",
"		\"data\": \"./data/\",",
"		\"kubeloader\": {",
"			\"server-js\": \"./server_scripts/\",",
"			\"client-js\": \"./client_scripts/\",",
"			\"startup-js\": \"./startup_scripts/\"",
"		}",
"	},",
"	\"dependencies\": { ",
"		\"examplemod\": ",
"			\"forge\": {",
"				\"type\": \"required\",",
"				\"versionRange\": \"\",",
"				\"ordering\": \"NONE\",",
"				\"side\": \"BOTH\"",
"			},",
"			\"fabric\": \"*\"",
"		}",
"	}",
"}"])
			)
		]
	}); // TODO: Add topics.

	if topics[topic].is_null() {
		println!("Topic does not exists.\nTry '{}' to see topics.", "modinator --doc LIST".bold())
	} else {
		println!("{}", topics[topic][1].as_str().unwrap_or(""));
		if topic=="LIST" {
			for (name, content) in topics.as_object().unwrap() {
				println!("  {name} — {}", content[0].as_str().unwrap_or(""));
			}
		};
	}
}

pub fn trydoc(topic: &str) {
	print!("{}", "[HELP] For more information".blue());
	if topic.to_ascii_uppercase()=="CLI" {
		println!("{}{}", " about CLI usage, type:\n ▐".blue(), "modinator --help".on_bright_black())
	} else {
		println!("{}", ", type:".blue());
		println!("{}{}{}", " ▐".blue(), "modinator --doc ".on_bright_black(), topic.to_ascii_uppercase().on_bright_black());
	};
}
