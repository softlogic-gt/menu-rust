<?php

// Ids tree, three levels. The active leaf is two branches deep: both ancestors open,
// the sibling branch stays collapsed, and branch ids are numbered depth first.

use Csgt\Menu\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    foreach (['a1a', 'a1b', 'a2', 'b1', 'c'] as $name) {
        Route::get("/$name", fn () => '')->name("$name.index");
    }
    $app['router']->getRoutes()->refreshNameLookups();

    session()->put('menu-selected', 'a1a.index');

    $items = collect([
        ['id' => 1, 'parent_id' => 0, 'name' => 'A', 'route' => null, 'icon' => 'fa fa-a'],
        ['id' => 2, 'parent_id' => 1, 'name' => 'A1', 'route' => null, 'icon' => 'fa fa-a1'],
        ['id' => 3, 'parent_id' => 2, 'name' => 'A1a', 'route' => 'a1a.index', 'icon' => null],
        ['id' => 4, 'parent_id' => 2, 'name' => 'A1b', 'route' => 'a1b.index', 'icon' => null],
        ['id' => 5, 'parent_id' => 1, 'name' => 'A2', 'route' => 'a2.index', 'icon' => null],
        ['id' => 6, 'parent_id' => 0, 'name' => 'B', 'route' => null, 'icon' => 'fa fa-b'],
        ['id' => 7, 'parent_id' => 6, 'name' => 'B1', 'route' => 'b1.index', 'icon' => null],
        ['id' => 8, 'parent_id' => 0, 'name' => 'C', 'route' => 'c.index', 'icon' => null],
    ]);

    return [
        'items' => $items->all(),
        'selected' => 'a1a.index',
        'html' => (new Menu)->getMenu($items),
    ];
};
