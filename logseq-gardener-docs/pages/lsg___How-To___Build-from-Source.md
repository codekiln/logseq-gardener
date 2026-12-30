tags:: [[Diataxis/How-To]]
see-also:: [[lsg/How-To/Install-with-mise]], [[lsg/How-To/Contribute-a-Change]]

- # How To Build the [[lsg/CLI]] from Source
	- ## Overview
		- I recommend [[lsg/How-To/Install-with-mise]] unless you want a change that no release holds yet. For that change, build `lsg` from a checkout of the repository: [[mise]] installs the pinned Rust toolchain and build tools, and [[Cargo]] builds `lsg`.
	- ## Prerequisites
		- [[mise]] and [[Git]].
		- The native linker for your platform: Xcode command-line tools on macOS, a C build toolchain on Linux, or Visual Studio C++ build tools on Windows.
	- ## Main Installation Steps
		- ### 1. Get the source and its tools
			- ```sh
			  git clone https://github.com/codekiln/logseq-gardener.git
			  cd logseq-gardener
			  mise install
			  ```
			- mise may ask you to trust the checked-out configuration before it installs the pinned tools. Run `mise trust`, then `mise install` again.
		- ### 2. Build the [[lsg/CLI]]
			- Run `mise run build:release`. It creates `target/release/lsg`, or `target/release/lsg.exe` on Windows. The first build downloads development tools and dependencies.
			- Run `./target/release/lsg help` to check the build. On Windows, run `target/release/lsg.exe help`.
			- If the build fails when it links `lsg`, install the **native linker for your platform** from the prerequisites.
		- ### 3. Put the [[lsg/CLI]] on your PATH
			- Run `mise exec -- cargo install --path . --locked`. It installs `lsg` into Cargo's binary folder, usually `~/.cargo/bin`.
			- Add that folder to PATH and run `lsg version`.
	- ## Optional Steps
		- ### Run the contributor tasks
			- If you build from source to change `lsg`, [[lsg/How-To/Contribute-a-Change]] walks through a change. The contributor tasks, such as `mise run ci`, use Bash, and CI runs them on Linux. [[lsg/Ref/Project-Checks]] lists them.
