use gpui::*;


struct TTT {
    move_count: u8,  
    board_state: [[char; 3];3], 
    game_state: bool,
}

impl TTT {
    fn increment_move(&mut self){
        self.move_count += 1;
    }
    fn check(&self) -> Option<(usize, usize)>{
        for i in 0..3{
            if self.board_state[i][0] != ' ' && self.board_state[i][0] == self.board_state[i][1] && self.board_state[i][1] == self.board_state[i][2]{
                return Some((i, 0));
            }
            if self.board_state[0][i] != ' ' && self.board_state[0][i] == self.board_state[1][i] && self.board_state[1][i] == self.board_state[2][i]{
                return Some((i, 1));
            }
        }
        if self.board_state[0][0] != ' ' && self.board_state[0][0] == self.board_state[1][1] && self.board_state[1][1] == self.board_state[2][2]{
            return Some((0,2));
        }
        if self.board_state[0][2] != ' ' && self.board_state[0][2] == self.board_state[1][1] && self.board_state[1][1] == self.board_state[2][0]{
            return Some((1,2));
        }
        None
    }
}
    



impl Render for TTT{
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self> ) -> impl IntoElement{
        let x: char = 'X';
        let o: char = 'O';
        div()
            .grid()
            .grid_rows(3)
            .grid_cols(3)
            .bg(rgb(0x505050))
            .size(px(600.0))
            .justify_center()
            .items_center()
            .shadow_lg()
            .border_color(rgb(0x0000ff))
            .text_3xl()
            .text_color(rgb(0x050505))
            .children((1..=9).map(|button_id| {
                let i = button_id.clone();
                div()
                    .id(SharedString::from(button_id.to_string()))
                    .size_8()
                    .bg(gpui::white())
                    .child(self.board_state[(i-1)/3][(i-1)%3].to_string())
                    .size(px(200.0))
                    .flex()
                    .justify_center()
                    .items_center()
                    .hover(|style| {style.bg(rgb(0xdadada))})
                    .border_1()
                    .border_color(rgb(0x505050))
                    .on_click(cx.listener(move |this, _, _window, _cx|{
                        if this.game_state != false && this.board_state[(i-1)/3][(i-1)%3] == ' ' {
                            this.board_state[(i-1)/3][(i-1)%3] = if this.move_count % 2 == 0 {x} else {o};
                            println!("Board state: {:?}", this.board_state);
                            if let Some(win) = this.check(){
                                println!("{} wins", if this.move_count % 2 == 0 {x} else {o});
                                this.game_state = false;
                            }
                            this.increment_move();
                        }
                    }))
            }))
    }
}


fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(600.0), px(600.0)), cx);
        cx.activate(true);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_cx| TTT {move_count: 0, board_state: [[' ';3];3], game_state: true}),
        )
        .unwrap();
    });
}
