# seats.blasto

```blasto
/// Count seats for guests and staff.
/// test(seats(3, 1) === 4);
function seats(guests: u32, staff: u32): u32 {
    return guests + staff;
}

test(seats(0, 2) === 2);

function main(): void {
    console.log(seats(3, 1));
}
```
