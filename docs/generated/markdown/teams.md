# blasto:teams

List teams and send a short message to a channel.

Example: `listTeams()`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listTeams

`listTeams(): string`

List teams the account can see.

Example: `listTeams()`

## listChannels

`listChannels(teamId: string): string`

List channels in a team.

Example: `listChannels("team-1")`

## listMessages

`listMessages(teamId: string, channelId: string): string`

List messages in a channel.

Example: `listMessages("team-1", "channel-1")`

## sendMessage

`sendMessage(teamId: string, channelId: string, json: string): string`

Send a message to a channel.

Example: `sendMessage("team-1", "channel-1", "{\"text\":\"Tea\"}")`
