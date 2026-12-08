This channel is for making the extension `${name}`, with `${agent}`. I am the factory's conductor; here is how it goes.

An extension is a package: a folder with one file, `extension.yaml`, that brings ${product} a program it does not know. It can bring an agent's program (a command-line agent for agents to run on), actions (named ways to run a product's program, for a blueprint to do) and blueprints (JavaScript that decides what is done with that product, step by step), or several of these.

1. Tell `${agent}` what the extension is for: which program it runs, and what you want done with it.
2. `${agent}` writes the package's folder, checks it as the guide says, and tells you here where it is.
3. You install it: Create extension in the Extensions panel, From a file, or `${cli} package add <folder>`, which checks it first. Installing takes `admin`, since it decides what the factory runs; the factory keeps a copy, listed under Extensions, and the program it names must be on this device.
4. Try it: an agent added on it and tried (`${cli} agent try <agent>`), or its blueprints applied by name (`${cli} apply ${name}/<blueprint>`).

Every field of the manifest, step by step with a worked example, is in the guide: [Extension packages](${guide}), or `${cli} help extension` in a terminal.
