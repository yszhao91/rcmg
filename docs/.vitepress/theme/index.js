// 文档使用系统中文/拉丁字体，不附带来源声明缺失的额外字体二进制。
import DefaultTheme from 'vitepress/theme-without-fonts';
import ExampleCatalog from '../components/ExampleCatalog.vue';
import AlgorithmLabs from '../components/AlgorithmLabs.vue';
import ExampleDirectory from '../components/ExampleDirectory.vue';
import ExamplePage from '../components/ExamplePage.vue';
import ExampleLanding from '../components/ExampleLanding.vue';
import './style.css';
import './clarity.css';
import './audit.css';

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component('ExampleCatalog', ExampleCatalog);
    app.component('AlgorithmLabs', AlgorithmLabs);
    app.component('ExampleDirectory', ExampleDirectory);
    app.component('ExamplePage', ExamplePage);
    app.component('ExampleLanding', ExampleLanding);
  },
};
