# Contributing

Thank you for helping. Ideas, bug reports and pull requests are all welcome.

## Report a bug or share an idea

[Open an issue](https://github.com/Gabirell/GabeLogic/issues/new/choose) and
pick *Something does not work* or *An idea*. Say what you did, what you
expected and what happened; a screenshot helps.

## Change the code

1. Fork, then build and run it ([Getting started](docs/GETTING-STARTED.md)).
2. Make your change. Where things are: [README → Inside the repo](README.md#inside-the-repo).
3. Before the pull request, both of these must pass (CI runs them too, on
   macOS and Linux):

```sh
cargo test --release --workspace
cargo run --release -p gabelogic -- --check     # ends with: 26 of 26 examples fine
```

4. If the window changed, add or update a screenshot in `docs/shots/`
   (`gabelogic --project DIR --frames 100 --screenshot docs/shots/NAME.png --size 1600x1000`)
   and say in [GUIDE.md](GUIDE.md) how to use what you added.

## A new box

A box is a `.luau` file in `boxes/` (see [GUIDE → Your own boxes](GUIDE.md#your-own-boxes)).
Boxes in `boxes/engine/` come from Gabe Engine (written by `tools/engine-export`);
change those in the engine, not here.

## Style

Plain words in the interface and the docs: say what something does for the
person making a game, not how it is built. Code comments the same.
