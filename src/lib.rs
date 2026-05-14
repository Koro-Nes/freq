pub mod app;
pub mod commands;
pub mod data;
pub mod ui;

use crate::app::app::App;

pub fn run() -> std::io::Result<()> {
    let app = App::init()?;
    app.run()
}
