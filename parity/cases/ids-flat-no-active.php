<?php

// Ids tree, only leaves, nothing selected.

use Csgt\Menu\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/home', fn () => '')->name('index.index');
    Route::get('/users', fn () => '')->name('users.index');
    Route::get('/roles', fn () => '')->name('roles.index');
    $app['router']->getRoutes()->refreshNameLookups();

    session()->put('menu-selected', 'other.index');

    $items = collect([
        ['id' => 1, 'parent_id' => 0, 'name' => 'Home', 'route' => 'index.index', 'icon' => 'fas fa-home'],
        ['id' => 2, 'parent_id' => 0, 'name' => 'Users', 'route' => 'users.index', 'icon' => 'fa fa-users'],
        ['id' => 3, 'parent_id' => 0, 'name' => 'Roles', 'route' => 'roles.index', 'icon' => 'fa fa-lock'],
    ]);

    return [
        'items' => $items->all(),
        'selected' => 'other.index',
        'html' => (new Menu)->getMenu($items),
    ];
};
