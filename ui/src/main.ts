import '@fontsource-variable/geist';
import '@fontsource-variable/nunito';
import '@fontsource-variable/dynapuff';
import './app.css';
import { paintBrand } from './brand';
import { mount } from 'svelte';
import App from './App.svelte';

paintBrand(document.documentElement);
mount(App, { target: document.getElementById('app')! });
