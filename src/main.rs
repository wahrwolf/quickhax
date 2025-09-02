use anyhow::Result;

mod firmware;
use firmware::{BoardFascade, BoardConfig, BoardDisplayConfig};

mod tui;
use tui::handle_user_session;

fn main() -> Result<()> {

    let board_config = BoardConfig::get_esp32c3_config()?;
    let display_config = BoardDisplayConfig::get_ssd1306_config();
    let mut board = BoardFascade::from_config(board_config, display_config)?;
    board.init()?;
    handle_user_session(board)?;
    Ok(())
}
