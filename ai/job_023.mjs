// Worked example for shop-addition.json and rounding-reply.json.
console.log(`50% off (all amounts in cents)
Before rounding, the discount and the final total are each half the price.

Price   Exact half   Tie    Round discount, then subtract   Round final total
  100         50     none          100 − 50 = 50                   50
  101         50.5   up            101 − 51 = 50                   51
  101         50.5   down          101 − 50 = 51                   50

Only the 101-cent order differs. Rounding the discount up costs the customer
one cent less than rounding the total up. Rounding down reverses the difference.

The shop owner decides which amount to round and how to handle half-cent ties.`);
