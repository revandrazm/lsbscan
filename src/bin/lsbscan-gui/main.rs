use iced::Element;
use iced::widget::Column;

#[derive(Default)]
struct App;

#[derive(Debug, Clone)]
enum Message {}

fn main() -> iced::Result {
    iced::application(App::default, update, view)
        .title("lsbscan")
        .run()
}

fn update(_app: &mut App, message: Message) {
    match message {}
}

fn view(_app: &App) -> Element<'_, Message> {
    Column::new().into()
}
