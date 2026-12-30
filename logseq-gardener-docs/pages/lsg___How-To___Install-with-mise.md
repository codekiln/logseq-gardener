tags:: [[Diataxis/How-To]]
see-also:: [[lsg/How-To/Install-a-Release-Archive]], [[lsg/How-To/Build-from-Source]]

- # How To Install the [[lsg/CLI]] with [[mise]]
	- ## Overview
		- I recommend using [mise](https://mise.jdx.dev/) to install the latest version of the [[lsg/CLI]] from its [GitHub Releases](https://github.com/codekiln/logseq-gardener/releases).
	- ## Prerequisites
		- a computer with one of the following combinations of operating systems and chip architectures:
			- supported
				- macOS
					- Apple silicon
					- x86 / Intel
				- Linux on x86-64
				- Windows on x86-64
		- mise, installed and **activated in your shell**, as per mise's [Getting Started](https://mise.jdx.dev/getting-started.html).
	- ## Main Installation Steps
		- ### 1. Install the `lsg` command-line tool
			- You can install the [[lsg/CLI]] globally, or on a per-project / per-folder basis.  I recommend installing it in each logseq garden that you want to use it in. You can also install it globally for your user on the computer. Personally, I do both, so that I only have one version of `lsg` installed at once, and also my projects document that they work well with it, individually and separately, as well. You can choose either or both. If this is your first time and you don't have a logseq knowledge garden just yet, I recommend only running the first one, which installs it globally.
			  id:: 23ecf0c0-bef8-45bf-8fa8-26a273de5901
				- ```sh
				  # to make the tool globally installed, 
				  # use mise's `-g` or global installation method.
				  mise use -g github:codekiln/logseq-gardener
				  # to only add the `lsg` tool in the current working directory, 
				  # limited to the current project, use this method, which adds a 
				  # mise.toml to the current directory.
				  mise use github:codekiln/logseq-gardener
				  ```
			- These commands install the newest release, and adds `"github:codekiln/logseq-gardener" = "latest"` to the `[tools]` table of the [[mise/Config/toml]], which you should commit to your project or your dotfiles repository so that dependency can be installed elsewhere or updated by mise later. In the case that you picked the per-project installation, committing this to the repo and adding the instruction for others to run `mise install` to your project's `README.md` should ensure others get the `lsg` tool as well. 
		- ### 2. Check the install
			- Run `lsg --version`. It prints the version mise installed, such as `lsg 0.0.8`.
			- If you get `command not found` or something similar, please double check you have [[mise]] installed and **activated in your shell**, as per mise's [Getting Started](https://mise.jdx.dev/getting-started.html). You may need to restart your shell the first time after adding the necessary line to your shell initialization script before the tools installed with it are available on your shell's path.
	- ## Optional Installation Steps
		- ### Install without [[mise]]
			- [[lsg/How-To/Install-a-Release-Archive]]
		- ### Install from source 
			- [[lsg/How-To/Build-from-Source]] 
		- ### Pin a particular version of the [[lsg/CLI]] to install
		  collapsed:: true
			- if you prefer to always install a particular version of [[lsg/CLI]] instead of just whatever the latest version happens to be at the moment, then instead of the commands above, you would use:
				- ```sh
				  mise use github:codekiln/logseq-gardener@0.0.8
				  ```
			- The project's `mise.toml` then holds `"github:codekiln/logseq-gardener" = "0.0.8"`, and `mise install` installs 0.0.8 for everyone who works on the project.
			- `mise use --pin github:codekiln/logseq-gardener` records the version that `latest` resolves to, such as `0.0.8`. Add `-g` to either command to pin the version of the global install.
		- ### Try it out without installing it in a persistent way
			- `mise exec`, or its short form `mise x`, runs a version of `lsg` without adding it to a config file. mise installs the version first if it is missing.
				- ```sh
				  mise x github:codekiln/logseq-gardener@0.0.8 -- lsg --version
				  ```
			- This command should print something like  `lsg 0.0.8`. You can call any of the `lsg` command line arguments this way. See [[mise]]'s documentation for more information on `mise exec`
		- ### Check the [[lsg/CLI]]'s checksums
		  collapsed:: true
			- If you're curious why you might want to do this, ask your favorite tool or assistant "why should I check the checksums of the software I install from github?"
			- Each release holds an archive for each platform and, beside it, a `.sha256` file with the archive's SHA-256 checksum, such as `logseq-gardener-aarch64-apple-darwin.tar.xz.sha256`.
			- mise takes the archive's expected checksum from the SHA-256 digest that GitHub's API reports for each file of a release. It reads that release data from [mise-versions](https://mise-versions.jdx.dev), a shared cache of public GitHub release data, or from GitHub itself. When the release data has no digest for the archive, mise downloads the archive's `.sha256` file and reads the checksum from it.
			- GitHub reports a digest for every file of every `lsg` release, so mise checks each archive against its digest, which is the same SHA-256 checksum that the `.sha256` file holds.
			- After the download, mise computes the archive's SHA-256 hash and compares it with the expected checksum. When they differ, mise stops with a checksum mismatch error before it unpacks the archive, and `lsg` stays uninstalled.
			- In a project that turns on lockfiles with `lockfile = true` under `[settings]` in `mise.toml`, `mise use` writes `mise.lock`, which records the archive address and checksum for each platform. Later installs in that project compare the download with the checksum in `mise.lock`.
			- mise also looks for GitHub artifact attestations and SLSA provenance for the archive. Releases of `lsg` publish neither, so the checksum is what mise verifies.
			- To check an archive yourself, follow [[lsg/How-To/Install-a-Release-Archive]].
	- ## Troubleshooting
		- If the shell reports `lsg: command not found`, mise is not activated in that shell. Activate it as mise's Getting Started guide shows, or run `lsg` through mise, as in `mise exec -- lsg --version`.
		- If mise reports a checksum mismatch, the downloaded archive differs from the checksum in the release data or in `mise.lock`, and mise has installed nothing. Report the error message in an [issue](https://github.com/codekiln/logseq-gardener/issues).
