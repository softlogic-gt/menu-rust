<?php

// tree(): active leaf two branches deep; both ancestors active, sibling branch not.

use Csgt\Utils\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    foreach (['a1a', 'a1b', 'b1'] as $name) {
        Route::get("/$name", fn () => '')->name("$name.index");
    }
    $app['router']->getRoutes()->refreshNameLookups();

    $selected = 'a1a.index';

    $items = collect([
        ['name' => 'A', 'route' => 'a', 'icon' => 'fa fa-a', 'parent_route' => null, 'has_children' => true],
        ['name' => 'A1', 'route' => 'a1', 'icon' => null, 'parent_route' => 'a', 'has_children' => true],
        ['name' => 'A1a', 'route' => 'a1a.index', 'icon' => null, 'parent_route' => 'a1', 'has_children' => false],
        ['name' => 'A1b', 'route' => 'a1b.index', 'icon' => null, 'parent_route' => 'a1', 'has_children' => false],
        ['name' => 'B', 'route' => 'b', 'icon' => 'fa fa-b', 'parent_route' => null, 'has_children' => true],
        ['name' => 'B1', 'route' => 'b1.index', 'icon' => null, 'parent_route' => 'b', 'has_children' => false],
    ]);

    return [
        'items' => $items->all(),
        'selected' => $selected,
        'nodes' => Menu::tree($items, $selected),
    ];
};
