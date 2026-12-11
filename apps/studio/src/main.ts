import { mount } from 'svelte';
import './styles/tokens.css';
import { routeExternalLinks } from './lib/platform';
import App from './App.svelte';

mount(App, { target: document.body });
routeExternalLinks();
