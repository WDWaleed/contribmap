import js from '@eslint/js'
import globals from 'globals'
import reactHooks from 'eslint-plugin-react-hooks'
import reactRefresh from 'eslint-plugin-react-refresh'
import tseslint from 'typescript-eslint'

export default tseslint.config(
    { ignores: ['dist', 'node_modules', 'coverage'] },
    {
        files: ['**/*.{ts,tsx}'],
        extends: [
            js.configs.recommended,
            ...tseslint.configs.recommendedTypeChecked,
            reactHooks.configs.flat.recommended,
            reactRefresh.configs.vite,
        ],
        languageOptions: {
            ecmaVersion: 2022,
            globals: globals.browser,
            parserOptions: {
                project: ['./tsconfig.app.json', './tsconfig.node.json'],
                tsconfigRootDir: import.meta.dirname,
            },
        },
        rules: {
            // The API is typed by hand and validated at the boundary, so a cast after
            // `assertSchemaVersion` and `assertKeys` is the one place `any` is honest.
            '@typescript-eslint/no-unsafe-assignment': 'error',
        },
    },
    {
        files: ['vite.config.ts', 'vitest.config.ts', 'eslint.config.js'],
        languageOptions: { globals: globals.node },
    },
    {
        files: ['**/*.test.{ts,tsx}', 'src/test/**'],
        languageOptions: { globals: globals.node },
        rules: {
            // Tests read goldens from disk and assert on shapes, which is the point.
            '@typescript-eslint/no-unsafe-assignment': 'off',
            '@typescript-eslint/no-unsafe-member-access': 'off',
            '@typescript-eslint/no-unsafe-argument': 'off',
        },
    },
)
