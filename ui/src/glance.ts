import '@fontsource-variable/geist';
import '@fontsource-variable/nunito';
import './app.css';
import { paintBrand } from './brand';
import { mount } from 'svelte';
import Glance from './Glance.svelte';

paintBrand(document.documentElement);
mount(Glance, { target: document.getElementById('app')! });
