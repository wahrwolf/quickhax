use anyhow::Result;
use crate::BoardFascade;
use std::{thread, time::Duration}; // for .kHz()

pub fn handle_user_session(mut board: BoardFascade) -> Result<()>{
    let available_hax = vec!["0x01", "0x02", "0x03"];

    let mut selected_option: u64 = 0;

    loop {
        board.clear_display()?;

        selected_option = if board.is_down_button_pressed() {
            selected_option - 1 + available_hax.len() as u64
        } else if board.is_up_button_pressed() {
            selected_option + 1
        } else {
            selected_option
        };

        selected_option = selected_option % available_hax.len() as u64;

        for (i, hax) in available_hax.iter().enumerate() {
            let message = if i as u64 == selected_option {
                format!("X {hax}")
            } else {
                format!("- {hax}")
            };
            board.display_text(&message, 10, (i as u64 * 20 + 10 ) as i32)?;
        }

        thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}
