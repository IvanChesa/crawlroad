import angular from 'angular-eslint';
import eslint from '@eslint/js';
import { defineConfig } from 'eslint/config';
import tseslint from 'typescript-eslint';

export default defineConfig([
  { ignores: ['dist/', 'dist-e2e/', '.angular/', 'src/app/words/report/'] },
  {
    files: ['**/*.ts'],
    extends: [
      eslint.configs.recommended,
      tseslint.configs.strict,
      tseslint.configs.stylistic,
      angular.configs.tsRecommended,
    ],
    processor: angular.processInlineTemplates,
    rules: {
      // Some components are an attribute of an element of the page: a row of a list, a drawing.
      '@angular-eslint/component-selector': 'off',
      '@typescript-eslint/no-invalid-void-type': ['error', { allowInGenericTypeArguments: true }],
      '@typescript-eslint/no-unused-vars': ['error', { ignoreRestSiblings: true }],
      '@angular-eslint/directive-selector': [
        'error',
        { type: 'attribute', prefix: 'app', style: 'camelCase' },
      ],
      // The pages that are crawled are hostile: what comes from them is text.
      'no-restricted-properties': [
        'error',
        ...['innerHTML', 'outerHTML', 'insertAdjacentHTML', 'srcdoc'].map((property) => ({
          property,
          message: 'What comes from a site is put as text.',
        })),
        ...['Html', 'Script', 'Style', 'Url', 'ResourceUrl'].map((what) => ({
          property: `bypassSecurityTrust${what}`,
          message: 'Angular is right not to trust it.',
        })),
      ],
    },
  },
  {
    // Playwright reads there which fixtures are used, even when they are none.
    files: ['e2e/**/*.ts'],
    rules: { 'no-empty-pattern': ['error', { allowObjectPatternsAsParameters: true }] },
  },
  {
    files: ['**/*.html'],
    extends: [angular.configs.templateRecommended, angular.configs.templateAccessibility],
    rules: {
      // It would need 'unsafe-inline' in the policy of the page. A binding does not.
      '@angular-eslint/template/no-inline-styles': ['error', { allowBindToStyle: true }],
      '@angular-eslint/template/eqeqeq': ['error', { allowNullOrUndefined: true }],
      // In a dialog it is where the keyboard starts: on the button that changes nothing.
      '@angular-eslint/template/no-autofocus': 'off',
      '@angular-eslint/template/elements-content': [
        'error',
        { allowList: ['appPage', 'appRich', 'appUrl'] },
      ],
      '@angular-eslint/template/button-has-type': 'error',
    },
  },
]);
