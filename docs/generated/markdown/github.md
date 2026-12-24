# blasto:github

Read a GitHub repository, issues, pull requests and users.

Example: `getRepo("cafe", "menu")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## getRepo

`getRepo(owner: string, repo: string): string`

Read a GitHub repository.

Example: `getRepo("cafe", "menu")`

## listIssues

`listIssues(owner: string, repo: string): string`

List issues in a GitHub repository.

Example: `listIssues("cafe", "menu")`

## createIssue

`createIssue(owner: string, repo: string, issueJson: string): string`

Create a GitHub issue from a JSON body.

Example: `createIssue("cafe", "menu", "{\"title\":\"Tea\"}")`

## getUser

`getUser(login: string): string`

Read a GitHub user by login.

Example: `getUser("cafe")`

## listPulls

`listPulls(owner: string, repo: string): string`

List pull requests in a GitHub repository.

Example: `listPulls("cafe", "menu")`
