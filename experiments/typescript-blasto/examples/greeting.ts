function greeting(name: string): string {
    const clean = name.trim();
    if (clean.length === 0) {
        return "Welcome!";
    }
    return `Welcome, ${clean}!`;
}

function main(name: string): void {
    console.log(greeting(name));
}
