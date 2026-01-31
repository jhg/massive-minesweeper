# Massive Multiplayer Online Minesweeper

Same rules like classic minesweeper, but everyone play together in the same board. Try your best to protect the board while you try to be the best.

## Additional rules

Soon.

## Development

Backend and frontend are build independently.

There is not authentication yet.

### Backend

Keeps all game and players state, accepting clients by websocket. It's authoritative, and clients does not have its own position, require to ask to server to move and which they can see.

###

A static web with vite. It connect to the server by websocket, and ask to the server which part of the board can see currently.

Does not know coordinates of position, it's to do some tricks from the backend. To move it needs to send how much move in x and y, with limit in how much can move every x time that will be enforced by the server.
