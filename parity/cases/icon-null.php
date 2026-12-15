<?php

// A leaf and a branch whose icon is null: no <i> element is rendered.

use Csgt\Menu\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/home', fn () => '')->name('index.index');
    Route::get('/users', fn () => '')->name('users.index');
    $app['router']->getRoutes()->refreshNameLookups();

    session()->put('menu-selected', 'index.index');

    $items = collect([
        ['id' => 1, 'parent_id' => 0, 'name' => 'Home', 'route' => 'index.index', 'icon' => null],
        ['id' => 2, 'parent_id' => 0, 'name' => 'Catalogs', 'route' => null, 'icon' => null],
        ['id' => 3, 'parent_id' => 2, 'name' => 'Users', 'route' => 'users.index', 'icon' => null],
    ]);

    return [
        'items' => $items->all(),
        'selected' => 'index.index',
        'html' => (new Menu)->getMenu($items),
    ];
};
