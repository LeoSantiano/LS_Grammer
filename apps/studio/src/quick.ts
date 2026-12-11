import { mount } from 'svelte';
import './styles/tokens.css';
import { routeExternalLinks } from './lib/platform';
import Quick from './Quick.svelte';

mount(Quick, { target: document.body });
routeExternalLinks();
