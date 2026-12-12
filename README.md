<h1>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="art/header-dark.png">
<img alt="MCModinator CLI" src="art/header-light.png">
</picture>
</h1>

<!-- TODO: Showcasing fast usage and experience of the modinator right after the presnetation. This section could be named "demonstration". -->
# Description

The Modinator is a tool designed to create Minecraft Mods using [data](https://datapack.wiki/) and [ressource](https://minecraft.wiki/w/Resource_pack) packs, combined with [KubeLoader](https://github.com/WhiseNT/kubeloader) technologies. (Using KubeJS depends on KubeLoader)
It is a CLI tool that uses common mods architectures to create "universal" mods.
The original project, [DatapackModinator](https://github.com/T0RNATO/datapackmodinator), was developed and archived by Tornato in Python. This new project is written in Rust and is curently under development on some new features, improvements and compatibility improvements.

# Quick Start

## 1. Download

Download the standalone CLI executable for your platform from [the release page](https://github.com/MAT-Services-ORG/mcmodinator/releases). If you're not used to command line interfaces, there is a TUI (need the CLI in the same folder) and [GUI (WIP)](https://github.com/MAT-Services-ORG/mcmodinator-gui) aviable.
> You still have to make it an executable on Linux. Ex: `chmod +x [file]`
You need a Terminal to show the TUI/CLI.

## 2. Project setup

Create a project folder containing your content (data/assets...) folders and a `pack.mcmeta` file:
> Minimal example:  

```json
{
    "pack": {
        "description": "My custom pack"
    },
    "modinator": {
        "id": "mymod",
        "display_name": "My Mod",
        "mod_version": "1.0.0",
        "authors": ["myself"],
        "license": "MIT",
	"forge_version": "[1,)",
	"neoforge_version": "[1,)" 
    }
}
```  

> See [Configuration](#configuration) for advanced options.
<!-- TODO: `[WARN] "" does not exists. Considering "".` appears when no icon. Change this. -->  

## 3. Build the mod

Run the executable from the project directory (you can place it in if necessary):

```accesslog
$ ./mcmodinator-cli_x86_64-linux-gnu 
MAT Modinator
Modinator status:
  Project path: .
  Input path: .
[DBUG] Parsing project archicture...
[DONE] Mod created at ./mymod-mod.jar
[DONE] Finished execution !
```  

> This example is for Linux, but you should get something similar on Windows.
See [Using Command Line](#using-command-line) for more information.

# Configuration

> For information about the compatibility mode, check the [DatapackModinator](https://github.com/T0RNATO/datapackmodinator) project.

On the new version, configuring the mod is made directly via the pack.mcmeta file:
> [!IMPORTANT]
> Comments aren't supported, remove them before running the modinator. <br>
> Check [pack.mcmeta](https://github.com/MAT-Services-ORG/mcmodinator/blob/main/pack.mcmeta) for the non-commented template.
<details>
<summary>PACK.MCMETA (with comments)</summary>

```jsonc
{
	"pack": {
		"description": "My custom pack",
		"pack_format": 121, // Optional
		"supported_formats": {
			"min_inclusive": 4,
			"max_inclusive": 121
		}
	},
	"modinator": {
		"id": "mymod", // Will also be the name of the output file, depending of the CLI Arguments.
		"display_name": "My Mod",
		"mod_version": "1.0.0",
		"authors": ["Myself"],
		"license": "MIT",
		"forge_version": "[1,)", // https://maven.apache.org/enforcer/enforcer-rules/versionRanges.html are supported as strings for "forge_version" and "neoforge_version". You can also use integers when exact versions.
		"neoforge_version": "[1,)" 
	},
	"paths": { // Values can be set to None for none.
		"icon": "./icon.png",
		"assets": "./assets/",
		"data": "./data/",
		"kubeloader": { // Require KubeLoader
			"server-js": "./server_scripts/",
			"client-js": "./client_scripts/",
			"startup-js": "./startup_scripts/"
		}
	},
	"dependencies": { 
		"examplemod": { // The identifier of the mod added as a dependency. Forge equivalent: Key modId.
			"forge": { // https://docs.minecraftforge.net/en/latest/gettingstarted/modfiles/ for more information.
				"type": "required", // "required", "", ""
				"versionRange": "", // Optional The acceptable version range of the language loader, expressed as a Maven Version Range. An empty string matches any version. ("" if none)
				"ordering": "NONE", // Optional Defines if the mod must load before ("BEFORE") or after ("AFTER") this dependency. If the ordering does not matter, return "NONE"
				"side": "BOTH" // "BOTH", "CLIENT", "SERVER"
			},
			"fabric": "*" // Version Range only. Optional. https://docs.fabricmc.net/develop/loader/fabric-mod-json#dependency-resolution
		}
	}
}
```

</details>

>McModinator `pack.mcmeta` architecture is made to be compatible with Vanilla packs.

Here:

- pack: Represents the official Minecraft pack metadatas. The PACK.MCMETA is made to permet compatibility with vanilla datapacks and ressourcepacks. Only the field `"description"` is used by the modinator.
- modinator: MCModinator-specific metadatas.
  - id: The generated mod ID, useful to manage mods for the modloaders
  - display_name: The displayed named in the mod menu.
  - mod_version: The version of the mod.
  - authors: A list of all authors that participed in the creation of the mod.
  - license: The mod license.
  - forge_version and neoforge_version: Version of Forge/Neoforge needed by the mod to work correctly. For more information, check the [Maven Versioning wiki page](https://maven.apache.org/enforcer/enforcer-rules/versionRanges.html).
- paths: Section for paths to specific configurations. Optionnal.
- dependencies: List of dependencies to add to the mod. Check [Forge](https://docs.minecraftforge.net/en/latest/gettingstarted/modfiles/) and [Fabric](https://docs.fabricmc.net/develop/loader/fabric-mod-json#dependency-resolution) wikis for definitions and versioning.

# Using command line

(For those who aren't familiar with command line, consider using the complementary TUIs files to have a minimal UI.)
<details>
<summary>CLI output</summary>

```accesslog
Usage: modinator [OPTIONS]

Options:
  -l, --legacy-parser  Uses legacy parsing system (Check https://github.com/T0RNATO/datapackmodinator/ for information)
  -d, --doc [<TOPIC>]  Print documentation
  -h, --help           Print help
  -V, --version        Print version

Project Options:
  -p, --project-path <FOLDER>  Define project path [default: .]
  -o, --output-path <FOLDER>   Define output folder [default: .]

Build Options:
  -m, --mod-build <BOOL or FILENAME>    Set Mod output [default: <ID>-mod.jar]
  -c, --cpack-build <BOOL or FILENAME>  Set ContentPack output [default: False (Set to "<ID>-CPack.jar" if True.)]
```

</details>

## Options

### Legacy parser `--legacy-parser`

The Legacy Parser ensures compatibility with projects created using [DatapackModinator](https://github.com/T0RNATO/datapackmodinator) wigout needing to change anything. It is possible than it does not include all the functionnalities and latest improvements. Considere updating to the new parsing system when possible.

### Doccumentation `--doc`

Shows the information needed in the terminal. Can be helpful for offline mode.
<br>To access a specific topic in the doccumentation, type `modinator -d <TOPIC>`.
<br>The list of topics is aviable by writing `modinator -d LIST`.

### Help `--help`

Just show the help like up.

### Version `--version`

Just shows the version you're in.

## Project Options

### Path of the Project `--project-path`

Just define the path of the project to work on.
Considered as the current working directory if none is set.

### Path for outputs `--output-path`

Just define where to create the files.
Considered as the current working directory if none is set.

## Build Options

All the options here define what you will or will not build and the filenames via a String or Boolean values.
<details>
<summary>Examples</summary>

```sh
modinator -m False -c True
```

> Create only a contentpack

```sh
modinator --mod-build "My Pack.jar"
```

> Create a mod file named `My Pack.jar`.
</details>

# Compiling MCModinator

> This part is reserved to people that wanna compile MCModinator from source.

## Prerequisites

To build this project, you need:

- [Rust Programming Language](https://rust-lang.org/tools/install/)
- Rust project dependencies:
  - [clap](https://crates.io/crates/clap)
  - [colored](https://crates.io/crates/colored)
  - [serde](https://crates.io/crates/serde)
  - [serde_json](https://crates.io/crates/serde_json)
  - [toml](https://crates.io/crates/toml)
  - [zip](https://crates.io/crates/zip)

## Building

Build presets for Visual Studio Code are aviable for Linux and Windows on [tasks.json](.vscode/tasks.json). If you want to compile it directly yourself, just run the default cargo command:

```sh
cargo build --release
```

> Add custom arguments if needed.
