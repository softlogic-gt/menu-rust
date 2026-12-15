<?php

// A leaf with route parameters, and one with an extra parameter that becomes a query string.

use Csgt\Menu\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/users/{id}', fn () => '')->name('users.show');
    Route::get('/roles/{role}/edit', fn () => '')->name('roles.edit');
    $app['router']->getRoutes()->refreshNameLookups();

    session()->put('menu-selected', 'users.show');

    $items = collect([
        ['id' => 1, 'parent_id' => 0, 'name' => 'Me', 'route' => 'users.show', 'icon' => null, 'params' => ['id' => '5']],
        ['id' => 2, 'parent_id' => 0, 'name' => 'Admin role', 'route' => 'roles.edit', 'icon' => null, 'params' => ['role' => 'admin', 'tab' => 'perms']],
    ]);

    return [
        'items' => $items->all(),
        'selected' => 'users.show',
        'html' => (new Menu)->getMenu($items),
    ];
};
