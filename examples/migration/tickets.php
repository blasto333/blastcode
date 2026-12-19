<?php
declare(strict_types=1);

function seats(int $guests, int $staff): int
{
    return $guests + $staff;
}

function admission(int $guests, int $staff, int $available): string
{
    $needed = seats($guests, $staff);
    if ($needed <= $available) {
        return "Welcome";
    } else {
        return "Waitlist";
    }
}
