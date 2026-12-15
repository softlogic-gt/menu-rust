<?php

// Records what PHP does with markup in name and icon: it writes them raw. The Rust port
// escapes them on purpose (docs/decisions/0002-escape-menu-labels.md).

use Csgt\Menu\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/tools', fn () => '')->name('tools.index');
    $app['router']->getRoutes()->refreshNameLookups();

    session()->put('menu-selected', 'none');

    $items = collect([
        ['id' => 1, 'parent_id' => 0, 'name' => 'Q&A <b>"tools"</b> it\'s', 'route' => 'tools.index', 'icon' => 'fa" onclick="x'],
    ]);

    return [
        'items' => $items->all(),
        'selected' => 'none',
        'html' => (new Menu)->getMenu($items),
    ];
};
