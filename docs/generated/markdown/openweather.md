# blasto:openweather

Call OpenWeather from a Blasto program.

Example: `current("tea")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## current

`current(q: string): string`

Read the current weather from OpenWeather and return the reply as text.

Example: `current("tea")`

## forecast

`forecast(q: string): string`

Read the weather forecast from OpenWeather and return the reply as text.

Example: `forecast("tea")`

## geocode

`geocode(q: string): string`

Look up items on OpenWeather and return the reply as text.

Example: `geocode("tea")`
