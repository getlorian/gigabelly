import '@fontsource-variable/dynapuff';
import { mount } from 'svelte';
import { BRAND } from '../brand';
import Art from './Art.svelte';

document.documentElement.style.setProperty('--orange', BRAND);
mount(Art, { target: document.getElementById('app')! });
