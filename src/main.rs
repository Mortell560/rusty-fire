use clap::Parser;

mod image_gen;
mod models;

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
struct Args {
    #[arg(default_value_t = 1000)]
    max_x: u32,

    #[arg(default_value_t = 1000)]
    max_y: u32,

    #[arg(default_value_t = 1_000_000)]
    max_iter: u64,

    #[arg(default_value_t = 5)]
    num_functions: u32,

    #[arg(long, default_value_t = 2.2)]
    gamma: f64,

    #[arg(long, default_value_t = 3)]
    supersample: u32,

    #[arg(long, short, default_value_t = String::from("fractal.png"))]
    output: String,
}

fn main() {
    let cli = Args::parse();
    image_gen::generate_flame(cli.max_x, cli.max_y, cli.output, cli.max_iter, cli.num_functions, cli.gamma, cli.supersample);
}
