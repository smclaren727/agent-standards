for form in '--help' '-h' 'help' 'init --help' 'init -h' 'check --help' 'check -h' 'hook --help' 'hook -h' 'verify --help' 'verify -h' 'loosening --help' 'loosening -h' 'changelog --help' 'changelog -h' 'docs --help' 'docs -h' 'upgrade --help' 'upgrade -h'; do
  agstd $form >../out 2>../err; code=$?
  if cmp -s ../out ../help.txt; then out=same; else out=differs; fi
  if [ -s ../err ]; then err=$(cat ../err); else err=empty; fi
  echo "agstd $form: exit $code, stdout $out, stderr $err"
done
rm -f ../out ../err
