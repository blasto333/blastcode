<?php
declare(strict_types=1);

// Extracted from discount.php without the command-line input and output.
function due(int $cents, int $pct): int
{
    return intdiv($cents * (100 - $pct), 100);
}
