<?php
declare(strict_types=1);

function byteCount(string $value): int {
    return strlen($value);
}

function lowerText(string $value): string {
    return strtolower($value);
}

function upperText(string $value): string {
    return strtoupper($value);
}

function tidy(string $value): string {
    return trim($value);
}

function containsPart(string $value, string $part): bool {
    return str_contains($value, $part);
}

function startsWith(string $value, string $part): bool {
    return str_starts_with($value, $part);
}

function endsWith(string $value, string $part): bool {
    return str_ends_with($value, $part);
}

function repeatText(string $value, int $count): string {
    return str_repeat($value, $count);
}

function swapText(string $search, string $replacement, string $subject): string {
    return str_replace($search, $replacement, $subject);
}

function cleanLabel(string $label): string {
    return str_replace('old', 'new', trim($label));
}

function markLabel(string $before, string $after, string $label): string {
    return str_replace(trim($before), strtoupper($after), $label);
}

function updateLabel(string $before, string $after, string $label): string {
    $search = trim($before);
    $replacement = strtoupper($after);
    $subject = trim($label);
    return str_replace($search, $replacement, $subject);
}
