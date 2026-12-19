function total(price: u32, quantity: u32): u32 {
    return price * quantity;
}

function main(price: u32, quantity: u32): void {
    console.log(total(price, quantity));
}
