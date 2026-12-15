<?php

// Plain labels (letters, digits, spaces, accents, hyphens): output must be identical with
// and without HTML escaping, so the Rust port (which escapes) matches PHP byte for byte.

use Csgt\Menu\Menu;
use Illuminate\Support\Facades\Route;

return function ($app) {
    Route::get('/reports/2024', fn () => '')->name('reports.2024.index');
    $app['router']->getRoutes()->refreshNameLookups();

    session()->put('menu-selected', 'reports.2024.index');

    $items = collect([
        ['name' => 'Reportes 2024 - Año fiscal', 'route' => 'reports.2024.index', 'icon' => 'fa-solid fa-chart-line', 'parent_route' => null, 'has_children' => false],
    ]);

    return [
        'items' => $items->all(),
        'selected' => 'reports.2024.index',
        'html' => (new Menu)->getMenu($items),
    ];
};
