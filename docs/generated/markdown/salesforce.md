# blasto:salesforce

Query Salesforce and read, create or update a record.

Example: `query("SELECT Id FROM Account")`

Native: yes. Workers: yes. WASI: no. Browser: no.

## query

`query(soql: string): string`

Run a Salesforce SOQL query.

Example: `query("SELECT Id FROM Account")`

## getRecord

`getRecord(sobject: string, id: string): string`

Read a Salesforce record by type and ID.

Example: `getRecord("Account", "001")`

## createRecord

`createRecord(sobject: string, bodyJson: string): string`

Create a Salesforce record from a JSON body.

Example: `createRecord("Account", "{\"Name\":\"Tea\"}")`

## updateRecord

`updateRecord(sobject: string, id: string, bodyJson: string): string`

Update a Salesforce record from a JSON body.

Example: `updateRecord("Account", "001", "{\"Name\":\"Tea\"}")`
