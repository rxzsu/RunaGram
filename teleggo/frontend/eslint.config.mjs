export default [
  {
    ignores: ['dist/**', 'node_modules/**', 'bindings/**', 'src/tdlib/api.ts'],
  },
  {
    files: ['src/**/*.ts'],
    rules: {
      '@typescript-eslint/no-explicit-any': 'off',
    },
  },
]
