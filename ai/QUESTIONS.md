# Open decisions for the sample apps

These are questions to bring to the people who use the app. All examples here are synthetic. Keep real answers private. The [offline review](README.md) can show one question or leave it for later.

## Tour

- **Tour operator · [The ride back](README.md#the-ride-back).** Imagine you [choose the return trip first](README.md#choose-which-ride-to-discuss-first) and the suggestion for that trip is about paid tickets. Would you want a question about the way out instead, or should the assistant wait? The [offline test](README.md#ask-about-the-other-ride-or-wait) compares `--first return` and `--only return`. Would your choice change if you’d already settled the return count?
- **Tour operator · [Pause both questions](README.md#pause-both-questions).** When you say the morning list can wait, should the assistant still ask how many guides ride home? If you pause both questions, how would you like to pick up where you left off?
- **Tour operator · [Resume one ride](README.md#resume-one-ride-with-a-reminder).** When you return to the bus list and the suggestion mentions only paid tickets, would a reminder about the guides help? If you leave the count open, when would you want to [see that reminder again](README.md#ask-again-on-the-next-visit)? Would [a guide confirming a seat](README.md#ask-again-after-a-guide-confirms) change your answer?
- **Tour operator · [A guide withdraws](README.md#ask-again-after-a-guide-withdraws).** The only guide who said yes is now unsure. Would you like another reminder about the count, or would you prefer to check the list yourself?
- **Tour operator · [The suggestion changes](README.md#ask-again-when-the-suggestion-changes).** You’ve already seen a reminder about the ride home. The suggestion now mentions guides instead of tickets. Would you want another reminder if nobody has changed their plans? What if the suggestion [points to guides, goes quiet and then returns](README.md#ask-again-when-the-guide-suggestion-returns)?

## Pottery class

- **Teacher · [Five arrivals](room-reply.json).** Zero seats are left. The demo says “Class full” and disables check-in. Should a sixth visitor also see an invitation to join a waiting list? Test the message separately from the count. A waiting list would need decisions about consent, access and when to delete names. The demo collects none.
- **Teacher · Four arrivals.** Would a reminder about the last seat help, or would it interrupt check-in? One [practice task](evaluate.mjs) asks for this reminder. The assistant currently stays quiet. Try both choices with teachers before changing the default.
- **Teacher · Starting over.** Should refreshing the page clear the count, or should only a deliberate reset do that? In the [step-by-step exercise](README.md#check-each-step), Undo frees one seat and the browser test uses refresh to reset. An accidental refresh during a class might lose the count.
- **Teacher · Nothing to undo.** Should the app explain why Undo is unavailable before the first arrival? The page disables the button. The exercise checks only actions that can run.

The [one-arrival example](room-addition.json) is a draft for reviewing a change. Only the empty class and two arrivals are in the baseline.

## Shop

- **Pricing owner · [Full discount](reply.json).** How much should a 500-cent order cost with 100% off? Confirm the amount before adding a pricing rule.
- **Pricing owner · [Pause one price or both?](README.md#pause-one-price-or-both)** If the 500-cent decision can wait, would you want a [reminder at 501 cents](README.md#would-a-reminder-at-another-price-help)? Should the shop still ask about rounding?
- **Pricing owner · [A third price](README.md#ask-at-a-third-price-or-wait).** After pausing both full discounts, would you want a reminder at 502 cents or prefer to [reopen one price](README.md#reopen-one-of-three-prices) yourself?
- **Pricing owner · [Half a cent](rounding-reply.json).** How should the shop round 50% off 101 cents? Decide whether to round the discount or the final amount, and how to handle a tie. Check that example alongside an amount that divides evenly.
- **Shop owner · Catalog unavailable.** What should a shopper see when the lookup fails? The [catalog example](catalog-review.json) already covers a paid item, a free item and a successful lookup with no price. A failed lookup must stop measurement. It cannot settle this question.
- **Shop owner · Earlier purchases.** When a price changes, should an old receipt still show what the customer paid? The SQLite exercise checks a fresh lookup only. Check an earlier receipt and a new order separately before adopting a rule.

## Restaurant

- **Restaurant owner · [Mobile builds](README.md#review-an-apps-services).** Once the service is connected, should the assistant ask when you want a build or wait until you bring it up? Each build still needs your approval.
- **Restaurant owner · [Lost connection](vibe-steakhouse-4.json).** Would you want a question about an existing build account, or just the status? Only you can decide whether to reconnect or sign up.

After a decision, draft a separate candidate and compare it with the trusted baseline. Review the decision before changing the app. A successful test cannot grant approval.
