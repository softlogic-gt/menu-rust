<?php

// tree(): has_children is trusted. A flagged item without children is an inactive branch with no children; an unflagged item with children is a leaf that still lists them.

use Csgt\Utils\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/lonely', fn () => '')->name('lonely.index');
    Route::get('/parent', fn () => '')->name('parent.index');
    Route::get('/child', fn () => '')->name('child.index');
    $app['router']->getRoutes()->refreshNameLookups();

    $selected = 'parent.index';

    $items = collect([
        ['name' => 'Lonely', 'route' => 'lonely.index', 'icon' => null, 'parent_route' => null, 'has_children' => true],
        ['name' => 'Parent', 'route' => 'parent.index', 'icon' => '', 'parent_route' => null, 'has_children' => false],
        ['name' => 'Child', 'route' => 'child.index', 'icon' => null, 'parent_route' => 'parent.index', 'has_children' => false],
    ]);

    return [
        'items' => $items->all(),
        'selected' => $selected,
        'nodes' => Menu::tree($items, $selected),
    ];
};
