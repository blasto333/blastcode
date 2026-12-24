# blasto:trello

List boards and update cards in Trello.

Example: `listBoards()`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listBoards

`listBoards(): string`

List boards.

Example: `listBoards()`

## listCards

`listCards(id: string): string`

List cards on a board.

Example: `listCards("board-1")`

## getCard

`getCard(id: string): string`

Read one card by ID.

Example: `getCard("card-1")`

## createCard

`createCard(json: string): string`

Create a card from JSON.

Example: `createCard("{\"name\":\"Order tea\"}")`

## updateCard

`updateCard(id: string, json: string): string`

Update a card from JSON.

Example: `updateCard("card-1", "{\"name\":\"Order tea\"}")`

## deleteCard

`deleteCard(id: string): string`

Delete a card.

Example: `deleteCard("card-1")`
