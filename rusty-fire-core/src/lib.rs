//! # Rusty-fire
//!
//! A simple library to generate flame fractals as png files
mod image_gen;
mod models;

/// Reexport to generate flame fractals
pub use image_gen::generate_flame;
