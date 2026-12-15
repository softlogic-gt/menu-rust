<?php

// Names tree (route / parent_route / has_children), active leaf inside a branch.

use Csgt\Menu\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/home', fn () => '')->name('index.index');
    Route::get('/catalogs/users', fn () => '')->name('catalogs.users.index');
    Route::get('/catalogs/roles', fn () => '')->name('catalogs.roles.index');
    Route::get('/reports/sales', fn () => '')->name('reports.sales.index');
    $app['router']->getRoutes()->refreshNameLookups();

    session()->put('menu-selected', 'catalogs.roles.index');

    $items = collect([
        ['name' => 'Home', 'route' => 'index.index', 'icon' => 'fas fa-home', 'parent_route' => null, 'has_children' => false],
        ['name' => 'Catalogs', 'route' => 'catalogs', 'icon' => 'fa fa-book', 'parent_route' => null, 'has_children' => true],
        ['name' => 'Users', 'route' => 'catalogs.users.index', 'icon' => 'fa fa-users', 'parent_route' => 'catalogs', 'has_children' => false],
        ['name' => 'Roles', 'route' => 'catalogs.roles.index', 'icon' => null, 'parent_route' => 'catalogs', 'has_children' => false],
        ['name' => 'Reports', 'route' => 'reports', 'icon' => 'fa fa-chart', 'parent_route' => null, 'has_children' => true],
        ['name' => 'Sales', 'route' => 'reports.sales.index', 'icon' => null, 'parent_route' => 'reports', 'has_children' => false],
    ]);

    return [
        'items' => $items->all(),
        'selected' => 'catalogs.roles.index',
        'html' => (new Menu)->getMenu($items),
    ];
};
