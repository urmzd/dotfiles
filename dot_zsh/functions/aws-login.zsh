# aws-login: sign in to the urmzd AWS SSO session (config in ~/.aws/config).
aws-login() {
  aws sso login --sso-session urmzd "$@"
}
