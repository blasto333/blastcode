# blasto:process

Read arguments, run another program and set the exit code.

Example: `args()`

Native: yes. Workers: no. WASI: no. Browser: no.

## args

`args(): string`

Return the program arguments as a JSON array. The program name is omitted.

Example: `args()`

## run

`run(program: string, argsJson: string): string`

Run another program and return JSON with code, stdout and stderr.

Example: `run("echo", "[\"Tea\"]")`

## exit

`exit(code: string): void`

End a command-line program with a u32 code from 0 to 255.

Example: `exit(0)`
