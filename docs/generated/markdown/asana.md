# blasto:asana

List and update tasks in an Asana project.

Example: `listTasks("today")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## listTasks

`listTasks(query: string): string`

List tasks that match a search.

Example: `listTasks("today")`

## getTask

`getTask(id: string): string`

Read one task by ID.

Example: `getTask("task-1")`

## createTask

`createTask(json: string): string`

Create a task from JSON.

Example: `createTask("{\"name\":\"Order tea\"}")`

## updateTask

`updateTask(id: string, json: string): string`

Update a task from JSON.

Example: `updateTask("task-1", "{\"name\":\"Order tea\"}")`

## deleteTask

`deleteTask(id: string): string`

Delete a task.

Example: `deleteTask("task-1")`
