# Rust-WebAssembly

A collection of six progressive projects exploring Rust and WebAssembly (Wasm). The projects start with the fundamentals of compiling Rust to Wasm and move through image processing, in-browser face and age detection, a front-end web app built with the Yew framework, a cloud-hosted Wasm service, and a cross-platform desktop application built with Tauri.

Each project lives in its own self-contained folder with its own dependencies and build setup, so they can be explored and run independently.

## Repository Structure

```
Rust-WebAssembly/
|-- .idea/
|-- wasm-rust-1-fundamental-wasm-mustah21/
|-- wasm-rust-2-image-processing-mustah21/
|-- wasm-rust-3-face-age-detection-mustah21/
|-- wasm-rust-4-tictactoe-yew-mustah21/
|-- wasm-rust-5-cloud-fibonacci-mustah21/
|-- wasm-rust-6-tauri-hsl-routes-mustah21/
```

## Folder Overview

### wasm-rust-1-fundamental-wasm-mustah21

The introductory project. It covers the core workflow of writing Rust code, compiling it to WebAssembly, and calling it from JavaScript in the browser. Start here to understand the toolchain and how Rust and JavaScript exchange data.

### wasm-rust-2-image-processing-mustah21

Image processing implemented in Rust and compiled to WebAssembly. It demonstrates running pixel-level computation in the browser at near-native speed, and how image data is passed between JavaScript and Wasm memory.

### wasm-rust-3-face-age-detection-mustah21

A face and age detection project that runs in the browser using Rust and WebAssembly. It builds on the image-handling concepts from the previous project and applies them to a machine learning style use case.

### wasm-rust-4-tictactoe-yew-mustah21

A Tic-Tac-Toe game built with Yew, a Rust framework for building front-end web applications that compile to WebAssembly. It shows component-based UI development, state management, and event handling written entirely in Rust.

### wasm-rust-5-cloud-fibonacci-mustah21

A Fibonacci calculation service that demonstrates running Rust compiled to WebAssembly in a cloud environment. It illustrates Wasm as a portable, lightweight execution format outside the browser.

### wasm-rust-6-tauri-hsl-routes-mustah21

A desktop application built with Tauri, which pairs a Rust backend with a web-based front end. It works with HSL (Helsinki Region Transport) route data, showing how to build a small cross-platform desktop tool on Rust.

## Prerequisites

Requirements vary per project. In general you will need:

- Rust, installed through [rustup](https://rustup.rs/)
- The WebAssembly target: `rustup target add wasm32-unknown-unknown`
- A Wasm build tool for the browser projects, such as [wasm-pack](https://rustwasm.github.io/wasm-pack/) or [Trunk](https://trunkrs.dev/) (commonly used with Yew)
- [Node.js](https://nodejs.org/) and npm for projects with a JavaScript front end
- The [Tauri prerequisites](https://tauri.app/start/prerequisites/) for the desktop project

Check the manifest files inside each project folder (such as `Cargo.toml` and `package.json`) for the exact dependencies and versions.

## Getting Started

Clone the repository and move into the project you want to explore:

```
git clone https://github.com/mustah21/Rust-WebAssembly.git
cd Rust-WebAssembly/wasm-rust-1-fundamental-wasm-mustah21
```

Then follow the build and run steps appropriate to that project's tooling. The projects are numbered in a suggested learning order, so working through them from 1 to 6 gives the smoothest progression.

## Author

[mustah21](https://github.com/mustah21)
