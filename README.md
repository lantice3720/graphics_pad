# Graphics Pad

Graphics Pad is a cross-platform solution for graphics development. It provides a desktop and mobile application for creating and browsing shaders, as well as minimal playground embed for web.

## Project Structure

The project is organized into several crates.

### IDE

Holds pipeline and shader information, allows semantic highlighting, etc. Would be useful for complex graphics.

### Highlighter

Provides fast syntax highlighting. Primarily for simple situations like shadertoy fragment shaders.

### Renderer

Does actual rendering using WebGPU.