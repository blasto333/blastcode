# blasto:mapbox

Call Mapbox from a Blasto program.

Example: `geocode("123")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## geocode

`geocode(id: string): string`

Look up items on Mapbox and return the reply as text.

Example: `geocode("123")`

## reverseGeocode

`reverseGeocode(id: string): string`

Look up the address of a map point with Mapbox and return the reply as text.

Example: `reverseGeocode("123")`

## directions

`directions(id: string): string`

Call directions on Mapbox and return the reply as text.

Example: `directions("123")`
