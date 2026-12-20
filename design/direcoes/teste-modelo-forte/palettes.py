from marks import *
import subprocess,sys
kit=Path(sys.argv[1])/'scripts'
for n,seed in zip(names,['#418aff','#00c6a1','#ff521d']):
 for theme in ['escuro','claro']:
    data=subprocess.check_output(['node',kit/'paleta.mjs',seed,'--tema',theme],encoding='utf8')
    Path(n,theme+'.txt').write_text(data,encoding='utf8')
    doc=Path(n,theme+'.md')
    doc.write_text('---\n'+data.split('\n\n')[0]+'\n---\n\n'+data.split('\n\n',1)[1],encoding='utf8')
    check=subprocess.run(['node',kit/'contraste.mjs',doc],capture_output=True,encoding='utf8')
    print(n,theme,check.returncode,check.stdout[-85:],check.stderr)
    with doc.open('a',encoding='utf8') as f:f.write('\n\n```\n'+check.stdout+'\n```\n')
