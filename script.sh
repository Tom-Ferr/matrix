echo -n $PATH > .path
echo ":~/.cargo/bin" >> .path
export PATH=$(cat .path)
rm -fr .path