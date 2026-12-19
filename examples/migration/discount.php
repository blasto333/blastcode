<?php
declare(strict_types=1);

// Contract for this comparison: unsigned 32-bit cents and a percentage from 0 to 100.
function due(int $cents, int $pct): int
{
    return intdiv($cents * (100 - $pct), 100);
}

if (PHP_INT_SIZE !== 8) {
    throw new RuntimeException('The reference calculation needs 64-bit PHP.');
}

foreach (json_decode(stream_get_contents(STDIN), true, 512, JSON_THROW_ON_ERROR) as [$cents, $pct]) {
    echo due($cents, $pct), PHP_EOL;
}
