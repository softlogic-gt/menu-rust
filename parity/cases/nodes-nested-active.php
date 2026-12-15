<?php

// tree(): active leaf inside a branch; the branch is active too, branches have url null.

use Csgt\Utils\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/home', fn () => '')->name('index.index');
    Route::get('/catalogs/users', fn () => '')->name('catalogs.users.index');
    Route::get('/catalogs/roles', fn () => '')->name('catalogs.roles.index');
    $app['router']->getRoutes()->refreshNameLookups();

    $selected = 'catalogs.roles.index';

    $items = collect([
        ['name' => 'Home', 'route' => 'index.index', 'icon' => 'fas fa-home', 'parent_route' => null, 'has_children' => false],
        ['name' => 'Catalogs', 'route' => 'catalogs', 'icon' => 'fa fa-book', 'parent_route' => null, 'has_children' => true],
        ['name' => 'Users', 'route' => 'catalogs.users.index', 'icon' => 'fa fa-users', 'parent_route' => 'catalogs', 'has_children' => false],
        ['name' => 'Roles', 'route' => 'catalogs.roles.index', 'icon' => null, 'parent_route' => 'catalogs', 'has_children' => false],
    ]);

    return [
        'items' => $items->all(),
        'selected' => $selected,
        'nodes' => Menu::tree($items, $selected),
    ];
};
