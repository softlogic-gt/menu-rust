<?php

// Ids tree, two levels, with the active leaf inside a branch.

use Csgt\Menu\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/home', fn () => '')->name('index.index');
    Route::get('/catalogs/users', fn () => '')->name('catalogs.users.index');
    Route::get('/catalogs/roles', fn () => '')->name('catalogs.roles.index');
    $app['router']->getRoutes()->refreshNameLookups();

    session()->put('menu-selected', 'catalogs.roles.index');

    $items = collect([
        ['id' => 1, 'parent_id' => 0, 'name' => 'Home', 'route' => 'index.index', 'icon' => 'fas fa-home'],
        ['id' => 2, 'parent_id' => 0, 'name' => 'Catalogs', 'route' => null, 'icon' => 'fa fa-book'],
        ['id' => 3, 'parent_id' => 2, 'name' => 'Users', 'route' => 'catalogs.users.index', 'icon' => 'fa fa-users'],
        ['id' => 4, 'parent_id' => 2, 'name' => 'Roles', 'route' => 'catalogs.roles.index', 'icon' => null],
    ]);

    return [
        'items' => $items->all(),
        'selected' => 'catalogs.roles.index',
        'html' => (new Menu)->getMenu($items),
    ];
};
