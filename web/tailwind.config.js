/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./app/**/*.{ts,tsx}", "./lib/**/*.{ts,tsx}"],
  darkMode: ["class", "class"],
  theme: {
  	extend: {
  		colors: {
  			bg: '#050510',
  			'bg-panel': '#0d0c16',
  			'bg-card': '#141226',
  			'text-primary': '#f7f2ff',
  			'text-muted': '#a0a0b7',
  			accent: '#e86e6f',
  			'accent-2': '#59e0da',
  			sidebar: {
  				DEFAULT: 'hsl(var(--sidebar-background))',
  				foreground: 'hsl(var(--sidebar-foreground))',
  				primary: 'hsl(var(--sidebar-primary))',
  				'primary-foreground': 'hsl(var(--sidebar-primary-foreground))',
  				accent: 'hsl(var(--sidebar-accent))',
  				'accent-foreground': 'hsl(var(--sidebar-accent-foreground))',
  				border: 'hsl(var(--sidebar-border))',
  				ring: 'hsl(var(--sidebar-ring))'
  			}
  		},
  		borderColor: {
  			border: 'rgba(255, 255, 255, 0.08)'
  		},
  		fontFamily: {
  			display: [
  				'-apple-system',
  				'BlinkMacSystemFont',
  				'Segoe UI',
  				'Noto Sans SC',
  				'PingFang SC',
  				'Hiragino Sans GB',
  				'Microsoft YaHei UI',
  				'Microsoft YaHei',
  				'system-ui',
  				'sans-serif'
  			]
  		}
  	}
  },
  plugins: [],
  corePlugins: {
    preflight: true
  }
};
