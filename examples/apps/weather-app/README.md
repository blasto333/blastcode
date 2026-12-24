# Weather desk

Look up a city to see its temperature, humidity and wind speed. Try Lisbon offline first. The sample always shows 20°C or 68°F.

Build the current source from the repository root. The first build downloads Rust packages. Run these commands in the same shell.

```sh
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo build --release --locked
"$CARGO_TARGET_DIR/release/blasto" --version
cd examples/apps/weather-app
"$CARGO_TARGET_DIR/release/blasto" check main.blasto
"$CARGO_TARGET_DIR/release/blasto" test main.blasto
"$CARGO_TARGET_DIR/release/blasto" build main.blasto -o "$CARGO_TARGET_DIR/weather"
"$CARGO_TARGET_DIR/weather" --sample --units f
```

```text
Lisbon, Portugal 68°F
2026-05-14T15:00 local | Humidity 62% | Wind 12.4 km/h
```

## Check your city

```sh
"$CARGO_TARGET_DIR/weather" "New York" --units f
"$CARGO_TARGET_DIR/weather" London --units c
```

The default is Celsius. The app sends the city to [Open-Meteo](https://open-meteo.com/) over HTTPS and asks for current weather at the first match. Check the country in the result. Times are local to that city. No key or AI is involved.

The app saves the last successful lookup in `.weather-cache.json` in the working directory. Repeat the same search within ten minutes to use it, even if you switch units. Delete that file to clear the search. Sample mode skips the network and cache.

## Open the dashboard

```sh
"$CARGO_TARGET_DIR/weather" --web --sample --port 8080
```

Open [Weather desk](http://127.0.0.1:8080/). Switch units with the button. Sample mode always shows Lisbon. To search other cities, stop the server with Ctrl+C and restart without `--sample`.

```sh
"$CARGO_TARGET_DIR/weather" --web --port 8080
```

In a second terminal, ask for the same data as JSON.

```sh
curl 'http://127.0.0.1:8080/api/weather?city=New%20York'
```

Check `error` first. On success it is empty, `celsius` is the temperature, `humidity` is a percentage, `wind` is in km/h and `code` is the weather code. The dashboard reads this reply using browser JavaScript. The local server uses Rust interop with tiny_http for HTML and text queries. Keep it on your own computer.
