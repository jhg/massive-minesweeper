mod board;

use std::net::SocketAddr;
use axum::extract::ConnectInfo;
use axum::extract::ws::WebSocket;
use axum::response::IntoResponse;
use axum::Router;
use axum::routing::any;

#[tokio::main]
async fn main() {
    let board = board::MinesweeperBoardGenerator::new(0);

    // draw in term a -10 - 10 region
    let x: i128 = 0;
    let y: i128 = 0;
    let size = 60;
    for y in y.wrapping_sub(size / 2)..=y.wrapping_add(size / 2) {
        for x in x.wrapping_sub(size / 2)..=x.wrapping_add(size / 2) {
            let cell = board.cell_at(&board::Position::new(x, y));
            let symbol = match cell {
                board::Cell::Mine => "·",
                board::Cell::Empty(n) => match n {
                    1 => "1",
                    2 => "2",
                    3 => "3",
                    4 => "4",
                    5 => "5",
                    6 => "6",
                    7 => "7",
                    8 => "8",
                    _ => " ",
                },
            };
            print!("{} ", symbol);
        }
        println!();
    }

    return;

    let app = Router::new()
        .route("/", any(ws_upgrade_handler))
        ;

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3333").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn ws_upgrade_handler(
    ws: axum::extract::ws::WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<std::net::SocketAddr>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, addr))
}

async fn handle_socket(socket: WebSocket, who: SocketAddr) {
    println!("New WebSocket connection from: {}", who);
    // Handle the WebSocket connection here
}
