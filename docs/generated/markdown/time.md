# blasto:time

Read the clock, write dates and pause for a short time.

Example: `nowIso()`

Native: yes. Workers: yes. WASI: no. Browser: no.

## nowIso

`nowIso(): string`

Return the current UTC time as ISO text.

Example: `nowIso()`

## nowUnixMs

`nowUnixMs(): string`

Return the current time in milliseconds since 1970, as text.

Example: `nowUnixMs()`

## formatUtc

`formatUtc(unixMs: string, pattern: string): string`

Write a Unix millisecond time with a UTC pattern.

Example: `formatUtc("1798018200000", "%Y-%m-%d")`

## parseIso

`parseIso(isoText: string): string`

Turn an ISO date or time into milliseconds, as text.

Example: `parseIso("2026-12-25")`

## sleepMs

`sleepMs(ms: string): string`

Pause, then return OK. ms is a u32.

Example: `sleepMs(500)`
