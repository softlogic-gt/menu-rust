<?php

// An empty collection renders nothing.

use Csgt\Menu\Menu;

return function ($app) {
    return [
        'items' => [],
        'selected' => null,
        'html' => (new Menu)->getMenu(collect()),
    ];
};
