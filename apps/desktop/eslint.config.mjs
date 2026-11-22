import js from '@eslint/js';
import ts from 'typescript-eslint';
import hooks from 'eslint-plugin-react-hooks';
export default [
  {ignores: ['dist/**', 'node_modules/**', 'src-tauri/**']},
  {files: ['src/**/*.{ts,tsx}'], ...js.configs.recommended},
  ...ts.configs.recommended.map(config => ({...config, files: ['src/**/*.{ts,tsx}']})),
  {files: ['src/**/*.{ts,tsx}'], plugins: {'react-hooks': hooks}, rules: {
    'react-hooks/rules-of-hooks': 'error', 'react-hooks/exhaustive-deps': 'error',
  }},
];
