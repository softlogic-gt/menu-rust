<?php

// PHP trusts has_children: a flagged item with no children renders an empty branch,
// and an unflagged item that does have children renders as a leaf (children are dropped).

use Csgt\Menu\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/lonely', fn () => '')->name('lonely.index');
    Route::get('/parent', fn () => '')->name('parent.index');
    Route::get('/child', fn () => '')->name('child.index');
    $app['router']->getRoutes()->refreshNameLookups();

    session()->put('menu-selected', 'child.index');

    $items = collect([
        ['name' => 'Lonely', 'route' => 'lonely.index', 'icon' => null, 'parent_route' => null, 'has_children' => true],
        ['name' => 'Parent', 'route' => 'parent.index', 'icon' => null, 'parent_route' => null, 'has_children' => false],
        ['name' => 'Child', 'route' => 'child.index', 'icon' => null, 'parent_route' => 'parent.index', 'has_children' => false],
    ]);

    return [
        'items' => $items->all(),
        'selected' => 'child.index',
        'html' => (new Menu)->getMenu($items),
    ];
};
