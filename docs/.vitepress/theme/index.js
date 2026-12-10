// 文档使用系统中文/拉丁字体，不附带来源声明缺失的额外字体二进制。
import DefaultTheme from 'vitepress/theme-without-fonts';
import Layout from './Layout.vue';
import {inject,onMounted} from 'vue';
import {guardHydrationNavigation} from '../hydration_navigation.mjs';
import ExampleCatalog from '../components/ExampleCatalog.vue';
import AlgorithmLabs from '../components/AlgorithmLabs.vue';
import ExampleDirectory from '../components/ExampleDirectory.vue';
import ExamplePage from '../components/ExamplePage.vue';
import ExampleLanding from '../components/ExampleLanding.vue';
import './style.css';
import './clarity.css';
import './audit.css';
const hydrationReady=Symbol('rcmg-hydration-ready');

export default {
  extends: DefaultTheme,
  Layout,
  setup(){
    DefaultTheme.setup?.();
    const ready=inject(hydrationReady,null);if(ready)onMounted(ready);
  },
  enhanceApp({ app,router }) {
    if(typeof window!=='undefined')app.provide(hydrationReady,guardHydrationNavigation(router,{
      currentHref:()=>location.href,navigate:href=>location.assign(href),
    }));
    app.component('ExampleCatalog', ExampleCatalog);
    app.component('AlgorithmLabs', AlgorithmLabs);
    app.component('ExampleDirectory', ExampleDirectory);
    app.component('ExamplePage', ExamplePage);
    app.component('ExampleLanding', ExampleLanding);
  },
};
