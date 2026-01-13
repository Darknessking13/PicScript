# PicScript API Reference

## Primitives

### `rect`
Draws a rectangle.
*   `x`, `y`: Position of top-left corner.
*   `width`, `height`: Dimensions.
*   `fill`: Fill color/gradient (optional).
*   `stroke`: Stroke color (optional).
*   `stroke-width`: Thickness of stroke (default: 1).
*   `rotation`: Rotation in degrees (optional).

### `circle`
Draws a circle.
*   `x`, `y`: Center position.
*   `radius`: Radius of the circle.
*   `fill`, `stroke`, `stroke-width`: Same as rect.

### `line`
Draws a line segment.
*   `x1`, `y1`: Start point.
*   `x2`, `y2`: End point.
*   `stroke`: Line color.
*   `stroke-width`: Line thickness.

### `polygon`
Draws a closed shape from points.
*   `points`: List of coordinates `[(x1,y1), (x2,y2), ...]`.
*   `fill`, `stroke`, `stroke-width`: Same as rect.

### `text`
Draws text.
*   `x`, `y`: Position.
*   `content`: Text string to display.
*   `size`: Font size (pixels).
*   `color`: Text color.

### `image` (Embedded)
Draws an external image.
*   `x`, `y`: Position.
*   `src`: Path to image file.
*   `width`, `height`: Dimensions (optional, defaults to original).

## Effects
Apply post-processing effects to the canvas.

*   `blur(radius)`: Gaussian blur.
*   `noise(amount)`: Adds random grain.
*   `grayscale()`: Converts to black and white.
*   `invert()`: Inverts colors.
*   `brightness(value)`: Adjusts brightness (-1.0 to 1.0).
*   `contrast(value)`: Adjusts contrast (0.0+).
*   `drop_shadow(x, y, blur, color)`: Adds layer shadow.

## Built-in Functions

### Math
*   `sin(x)`, `cos(x)`, `tan(x)`: Trigonometry (radians).
*   `sqrt(x)`: Square root.
*   `abs(x)`: Absolute value.
*   `floor(x)`, `ceil(x)`, `round(x)`: Rounding.
*   `min(a, b)`, `max(a, b)`: Comparison.
*   `rand()`: Random float 0.0 to 1.0.

### Utils
*   `print(val)`: Print value to console.
