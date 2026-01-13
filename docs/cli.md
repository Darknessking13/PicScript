# PicScript CLI Usage

PicScript is a command-line tool.

## Usage

```bash
picscript [OPTIONS] <INPUT> [OUTPUT]
```

## Arguments

*   `<INPUT>`: Path to the `.psc` script file to execute.
*   `[OUTPUT]`: (Optional) Path to save the output image. Overrides the `save` command in the script.

## Options

*   `-v`, `--verbose`: Enable verbose logging.
*   `--parse-only`: Checks syntax without rendering.
*   `--show-tokens`: Print the generated tokens (debugging).
*   `--show-ast`: Print the parsed Abstract Syntax Tree (debugging).

## Examples

Run a script:
```bash
picscript image.psc
```

Run and save to specific path:
```bash
picscript input.psc final_render.png
```

Debug syntax:
```bash
picscript --show-ast input.psc
```
