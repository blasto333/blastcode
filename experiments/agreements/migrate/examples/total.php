<?php
declare(strict_types=1);

// Three tickets at $5 each cost $15.
function total(int $price, int $quantity): int
{
    return $price * $quantity;
}
