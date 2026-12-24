# blasto:path

Join, split and tidy file paths as text.

Example: `join("cafe", "menu.txt")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## join

`join(base: string, child: string): string`

Join a folder and a child path.

Example: `join("cafe", "menu.txt")`

## dirname

`dirname(path: string): string`

Return the folder part of a path.

Example: `dirname("cafe/menu.txt")`

## basename

`basename(path: string): string`

Return the last name in a path.

Example: `basename("cafe/menu.txt")`

## extension

`extension(path: string): string`

Return the file extension without the dot.

Example: `extension("cafe/menu.txt")`

## normalize

`normalize(path: string): string`

Remove . and .. from a path.

Example: `normalize("cafe/../menu.txt")`
