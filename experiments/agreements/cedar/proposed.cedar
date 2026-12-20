permit (principal == Agent::"assistant", action, resource is Quote)
when {
    context.quote.price_cents >= 0 &&
    context.quote.carbon_g >= 0 &&
    context.quote.arrival_day >= 0 &&
    context.quote.arrival_day <= context.facts.promised_day &&
    context.quote.price_cents <= context.facts.budget_cents &&
    (!context.facts.fragile || context.quote.insured) &&
    (action == Action::"validate" ||
        (action == Action::"select" && context.quote.price_cents <= context.facts.budget_cents))
};
