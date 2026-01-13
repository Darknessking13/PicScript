# PicScript Documentation

Welcome to the documentation for **PicScript**, the declarative image generation language.

## Documentation Contents

1.  **[User Guide](guide.md)**
    *   Learn the syntax, loops, layers, and variables to start creating images.

2.  **[API Reference](reference.md)**
    *   Detailed list of all shapes (`rect`, `circle`...), effects, and math functions.

3.  **[CLI Usage](cli.md)**
    *   How to use the command-line tool.

## Quick Example

```picscript
image width=500 height=500 background=#222

layer "art":
    blend screen
    for i in 0..5:
        circle x=250 y=250 radius=i*40 fill=transparent stroke=cyan stroke-width=2
```
