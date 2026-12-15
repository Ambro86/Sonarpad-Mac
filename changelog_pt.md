Registo de alterações

Versão 0.5.8 - 15 de dezembro de 2026

1. O primeiro documento novo chama-se «Sem título». Os seguintes são numerados a partir de «Sem título 2». Depois de fechar ou guardar todos os documentos sem nome, o próximo volta a chamar-se «Sem título».

2. Ao guardar um ficheiro do SonarMusic ou do SonarTube, o botão «Cancelar» recebe imediatamente o foco para facilitar a utilização com o VoiceOver. Também pode premir Esc para interromper a transferência ou a conversão.

3. Se a lista de vozes da Microsoft estiver incompleta ou não for possível transferi-la, o Sonarpad acrescenta as vozes em falta a partir do catálogo integrado. Assim, pode voltar a encontrar a voz Elsa nas definições.

Versão 0.5.7 - 13 de dezembro de 2026

1. Quando o TMDB identifica um filme ou uma série de animação, o Sonarpad procura automaticamente o título no AniList. As ilustrações das personagens ajudam o Gemini a reconhecer quem aparece em cena. Se não houver uma correspondência fiável ou faltarem imagens, a audiodescrição prossegue normalmente.
2. O menu Editar permite desfazer, refazer, cortar, copiar, colar e selecionar tudo.
3. O menu de categorias de podcasts e as opções de velocidade, tom e volume da voz usam o idioma da interface.
4. Nas definições pode escolher fins de linha Unix (LF, predefinido) ou Windows (CRLF) para guardar texto. Ao abrir ficheiros, são reconhecidos também os fins de linha do Windows e do Mac clássico.
5. A reprodução e as transferências voltaram a funcionar no SonarTube e no SonarMusic.
6. Adicionado o DailyEmotion. Com a mesma interface do SonarTube, pode procurar vídeos e canais, adicioná-los aos favoritos e reproduzir ou transferir os vídeos.
7. Ao criar uma audiodescrição, pode dar instruções ao Gemini, como «Descreve sobretudo a roupa» ou «Detém-te nos olhares que as personagens trocam». Para um evento desportivo, experimente «Descreve sobretudo os lances do jogo». Também pode pedir uma linguagem mais simples ou um tom menos formal. Deixe o campo em branco para criar a audiodescrição como antes. O Sonarpad guarda as instruções para a próxima vez que abrir a aplicação, mesmo que feche a janela sem iniciar a audiodescrição. Pode alterá-las ou apagá-las a qualquer momento.

Versão 0.5.6 - 16 de novembro de 2026

1. Audiodescrições com elenco e fotografias do TMDB: introduza o título do filme ou série e, opcionalmente, o ano; escolha a produção, temporada e episódio. O Gemini recebe nomes e fotografias dos atores como indícios, nunca como identidades confirmadas. Os catálogos guardam os links das fotografias para reutilização. Para conteúdos animados, a audiodescrição não pode utilizar este serviço, pois fornece fotografias dos atores de dobragem, que não ajudariam a reconhecer as personagens dos desenhos animados. A implementação deste sistema não garante o reconhecimento das personagens a 100%, pois, por vezes, o TMDB não fornece fotografias de todas as personagens do elenco. No entanto, aumenta enormemente a fiabilidade do reconhecimento.

2. **Novidade: vozes Gemini em todo o Sonarpad!** Vozes naturais e expressivas, próximas da voz humana, para criar audiolivros e audiodescrições, ler notícias, livros e documentos e utilizar a síntese de voz nas funções do programa. Pode escolher Sonarpad AI com o seu código de acesso ou a sua chave API Gemini pessoal.

3. Sincronização na nuvem: adicionados os favoritos SonarMusic entre Windows, Mac e dispositivos móveis, incluindo músicas, álbuns, artistas e listas de reprodução. As listas existentes são unidas e as remoções explícitas são sincronizadas.

4. Podcasts: os marcadores automáticos e a posição de reprodução são sincronizados entre Windows, Mac e dispositivos móveis, incluindo episódios reproduzidos a partir da cache do Windows. As posições antigas não substituem as mais recentes; a conclusão e a remoção de marcadores também são sincronizadas.

Versão 0.5.5 - 12 de novembro de 2026

Corrigida a ação Abrir na pesquisa de locais e estabelecimentos: o local selecionado é agora aberto no editor à primeira tentativa, com o cursor no início. Melhorada também a gestão das janelas de pesquisa e resultados, bem como a navegação entre páginas.

Corrigida a abertura da sincronização na nuvem pelo menu Ficheiro: a janela de sincronização é agora aberta corretamente.

Versão 0.5.4 - 11 de novembro de 2026

- Adicionada sincronização na nuvem entre Windows, Mac e dispositivos móveis: favoritos de rádio e TV, fontes e pastas pessoais de notícias, podcasts e favoritos do SonarTube. Ligação por código temporário. Os artigos favoritos são preservados quando suportados. Sincronização manual com eliminações e registos de diagnóstico. Também são sincronizadas as preferências compatíveis: tipo de pesquisa, cidade da meteorologia e modo de corte. Controlos separados para coleções e preferências, com um limite de 32 KB para estas últimas.

1. SonarTube é o novo nome da reprodução de áudio em streaming, mantendo as mesmas funcionalidades. A pesquisa do YouTube permite escolher Todos, Vídeos, Listas de reprodução, Canais, Cursos ou Podcasts. A escolha é guardada e não afeta os links diretos.

2. Transcrição de áudio e vídeo mais rápida nos Mac compatíveis, com um novo motor otimizado para a CPU. Os Mac Apple Silicon em execução nativa usam a aceleração Metal, com regresso automático à CPU em caso de problemas. Os Mac Intel e a execução através do Rosetta usam a CPU. Mantêm-se a escolha do idioma e do modelo, as marcas temporais, o progresso e o cancelamento. O Catalina e os sistemas anteriores ao macOS 13.3 continuam a usar o motor anterior, também disponível como alternativa automática em caso de problemas. O novo motor descarrega o seu próprio modelo na primeira utilização e reutiliza-o nas transcrições seguintes.

3. Catálogo de rádios ampliado para o tornar mais rico e completo, com paginação dos resultados e gestão de duplicados.

4. Adicionada a função de cortar ficheiros multimédia: permite cortar áudio e vídeo, ouvir uma prévia dos cortes, dividir o ficheiro em várias partes, eliminar ou restaurar segmentos e unir os que forem mantidos. Também permite rodar o vídeo e adicionar uma faixa de áudio, com controlos de volume separados para o áudio original e a nova faixa, e repetição opcional. Melhorado Cortar ficheiro multimédia: as partes eliminadas são ignoradas nos deslocamentos e pré-visualizações e anunciadas como eliminadas. Nova área de comandos sem Option ou Command, ajuda F1, atalhos nos botões e seleção de partes com anúncio de voz. Tempos em horas, minutos e segundos, ajuste direto dos cortes e controlos da faixa adicionada apenas quando necessários. Gravação em vários formatos de áudio e vídeo com nome sugerido e sufixo traduzido; confirmação antes de fechar trabalho não guardado ou interromper uma exportação. Cortar ficheiro multimédia: guarde e reabra projetos Sonarpad (.sonarcut) para retomar sem recomprimir o ficheiro. Teclas GoldWave opcionais ([ início, ] fim, Delete para eliminar a seleção também no modo avançado) e limpar marcadores (Option+0, ou 0 na área de comandos), preservando os cortes aplicados e a posição de reprodução. As opções GoldWave e de substituição são memorizadas. A substituição do original exige confirmação e mantém uma cópia de segurança; os destinos existentes também são protegidos.

5. Audiodescrições atualizadas com as melhorias recentes do Windows: uma opção desativada por predefinição permite descrições durante vocalizações não verbais apenas após verificação pela IA, mantendo os diálogos protegidos. Adicionados o tom da voz e o volume do filme, guardados nos projetos, com prévia da mistura ao ajustar o volume original. Melhorada a retoma de trabalhos interrompidos, incluindo segmentos de compatibilidade: preservam-se a análise concluída, as vocalizações verificadas e os tempos visuais. Se o vídeo preparado for incompatível, o ponto de recuperação é preservado sem recomeçar do zero.

6. Adicionada a opção Enviar diagnóstico ao menu Ajuda: envie o registo e um relatório por email ao programador, com o seu nome e um email opcional para receber resposta. Já não é necessário procurar o registo em Application Support.

7. Adicionado Unir ficheiros multimédia em Ferramentas → Multimédia (Option+Shift+Y): une ficheiros de áudio ou vídeo pela ordem escolhida, com botões para adicionar, remover e reordenar ficheiros, seleção do formato de destino, progresso real e cancelamento. Os vídeos também podem ser unidos num ficheiro de áudio. Etiquetas uniformizadas com Converter pasta, campo Pasta a converter separado do botão de seleção e confirmações localizadas.

8. Adicionados Audiolivros em lote em Ferramentas → Leitura e conteúdos: adicionar documentos ou uma pasta, remover ficheiros da fila e escolher pasta de destino e formato MP3, M4B, M4A ou WAV. Usa a voz e as definições configuradas, cria um audiolivro por documento e permite subpastas. Protege os ficheiros existentes adicionando um número ao nome. Inclui progresso real, cancelamento, resumo e continuação após erros individuais. Reutiliza a cache e as tentativas de recuperação das vozes Microsoft.

9. Adicionada a função Gravar podcast em Ferramentas → Multimédia: microfone, áudio do sistema ou ambos, escolha do microfone, volumes separados, pausa e retoma sem silêncios adicionais e saída MP3, M4A ou WAV. Inclui tempo gravado, anúncios VoiceOver, progresso ao guardar com percentagem e confirmações localizadas antes de interromper o trabalho. As pistas são conservadas se a gravação do ficheiro falhar. O áudio do sistema requer macOS 13 ou posterior; o microfone continua disponível nas versões anteriores suportadas, incluindo Catalina.

10. Adicionado suporte para abrir vários documentos e alternar com Command+< (Command+> para voltar), ou pelo menu Janela. Ficheiro inclui Novo documento e Fechar documento. Cada documento mantém o texto, as alterações e a posição de leitura; ao sair são verificadas as alterações não guardadas de todos os documentos.

11. Adicionado SonarMusic em Multimédia: pesquisa de músicas, álbuns, artistas, listas e vídeos musicais, sugestões após escrever, navegação e paginação. Permite reprodução, gravação, transcrição e audiodescrição com IA através das ferramentas multimédia existentes.

12. Abertura mais rápida de vídeos do YouTube e faixas do SonarMusic, com alternativas automáticas se o primeiro método falhar.

13. Melhoradas as audiodescrições: ao ativar a leitura de textos no ecrã, passam também a ser lidos os créditos finais que o Gemini consegue identificar.

14. Melhorada a sincronização das audiodescrições: corrigido um problema em que, após longos trechos sem espaço para a narração, o Gemini podia continuar a descrever cenas anteriores em vez da cena atual.

15. Audiodescrições: se uma frase não couber no intervalo disponível, o Sonarpad tenta gerá-la novamente com a velocidade da síntese aumentada em 10% ou, se necessário, 15%, verificando a duração real. A velocidade é guardada apenas para essa descrição e mantida nas alterações, pré-visualizações e exportações seguintes; as outras frases permanecem inalteradas.

16. Audiodescrições: a pausa mínima necessária foi reduzida para 1,5 segundos. O Sonarpad pode assim produzir mais descrições, incluindo nas pausas curtas que antes não eram aproveitadas.

17. Audiodescrições: recuperação de frases excluídas por falta de espaço, verificando a duração real da síntese e, se necessário, aumentando a velocidade da voz em 10% ou, no máximo, 15%. As descrições já inseridas e os diálogos continuam protegidos; a velocidade é guardada no projeto para cada frase recuperada.

18. Adicionada a tradução integral para alemão do Sonarpad para macOS: interface, menus, calendário, audiodescrições, notícias, ferramentas multimédia e registo de alterações. O alemão pode ser selecionado nas definições.

19. Adicionada a pesquisa de locais e empresas em todos os idiomas, com resultados internacionais, descrições, classificações, número de avaliações, horários e sites quando disponíveis. Na interface italiana substitui as Páginas Brancas e Amarelas, mantendo os seus resultados e as pesquisas por nome e telefone. Nos outros idiomas está disponível apenas a pesquisa de locais e empresas.

20. Audiodescrições com IA: adicionada a opção «Permitir audiodescrições durante diálogos e comentários», desativada por predefinição. É especialmente útil para jogos de futebol, combates de wrestling e outros eventos desportivos em que os comentários contínuos deixavam pouco ou nenhum espaço para as descrições do Sonarpad, bem como para vídeos musicais. Quando ativada, as descrições podem ser reproduzidas durante a fala ou o canto, sem se sobreporem umas às outras. A escolha fica guardada no projeto para futuras edições e regenerações. Quando desativada, a proteção habitual dos diálogos mantém-se inalterada.

Versão 0.5.2 - 12 de outubro de 2026

Vozes Edge, audiodescrições e fiabilidade

1. Uma ligação Edge mais recente. O Sonarpad experimenta primeiro o novo serviço do Microsoft Edge, que já produziu áudio com sucesso nos testes. Se não estiver disponível, recorre à ligação anterior sem alterar a voz escolhida.

2. Menos interrupções. Se o Edge responder com HTTP 403, interromper a ligação ou rejeitar temporariamente um pedido, o Sonarpad tenta recuperar automaticamente. Com HTTP 429, espera mais tempo e respeita a pausa indicada pela Microsoft. Parar e Cancelar continuam disponíveis.

3. Frases completas sem recomeçar tudo. O Sonarpad aguarda a confirmação de fim (`turn.end`) antes de aceitar o áudio. Se estiver vazio, cortado ou danificado, descarta apenas essa parte e volta a gerá-la. Os trechos concluídos dos audiolivros são mantidos e as audiodescrições continuam a usar até oito sínteses em simultâneo. Foram também reforçadas as verificações das vozes lituanas, dos dicionários de voz e dos textos longos.

4. Diagnósticos mais claros. Os registos mostram qual das ligações Edge produziu realmente o áudio: a nova ou a anterior. Uma ligação aberta não é confundida com uma síntese concluída.

5. Testes de voz mais simples. Um novo teste de voz nas audiodescrições interrompe o anterior, e fechar as definições cancela o teste ativo. A recuperação da leitura e a verificação do áudio antes da reprodução também melhoraram.

6. Audiodescrições mais fiáveis. O Sonarpad trata melhor respostas inesperadas do Gemini e sessões expiradas. Se já existir uma geração Sonarpad AI em curso, aguarda o resultado sem iniciar outra. O cancelamento deixa de provocar erros falsos.

7. Ajuda para vídeos difíceis. Se os tempos do vídeo apresentarem problemas, o Sonarpad tenta pequenas correções apenas quando o processo normal falha. Nos casos mais complexos, pode preparar uma cópia para análise preservando o áudio original dos diálogos. O FFmpeg também pode recuperar áudio danificado, quando possível.

8. Mais uma opção quando as descrições não cabem. Se não for possível colocar nenhuma descrição nas pausas, o Sonarpad pode propor outra tentativa Breve. Só com consentimento explícito adicional poderá sobrepor a narração aos diálogos, baixando o volume original. A análise habitual mantém-se.

Versão 0.5.0 - 22 de setembro de 2026

Audiodescrição, Ferramentas e conversão em lote

1. Foram levadas para o macOS as melhorias mais recentes do motor de audiodescrição da versão Windows, com uma ponte Gemini mais robusta, melhor tratamento de segmentos de vídeo problemáticos e verificações mais fiáveis durante a análise e a reexportação.

2. Em «Criar audiodescrição com IA» é agora possível escolher entre «Usar a minha chave API Gemini» e «Usar Sonarpad AI». As duas credenciais são guardadas separadamente, pelo que mudar de modo não elimina nem a chave pessoal nem o código Sonarpad AI.

3. Ao usar Sonarpad AI, o crédito atual é apresentado num campo só de leitura, juntamente com os controlos para mostrar o código e pedir um novo.

4. Se um ficheiro contiver várias faixas de áudio, o Sonarpad pergunta qual deve ser analisada antes de criar a audiodescrição. A faixa escolhida é guardada no projeto e reutilizada nas operações seguintes.

5. Foi adicionada uma opção para reconhecer textos importantes apresentados no ecrã e tê-los em conta ao gerar as descrições.

6. A criação de audiodescrições pode agora, opcionalmente, produzir um vídeo final com a audiodescrição, além da saída de áudio normal. Foi também melhorado o tratamento de contentores e marcas de tempo quando é necessário um formato alternativo.

7. Foi melhorado o ducking do áudio original: a redução e a recuperação do volume em torno da narração são agora mais graduais, com pre-duck e libertação mais suaves.

8. Foi adicionado «Reanalisar segmento» ao editor de projetos de audiodescrição. O comando atua sobre a descrição selecionada e utiliza automaticamente o último modo global de IA escolhido, tal como no Windows.

9. O editor de projetos pode agora manter pendentes alterações a várias descrições ao mesmo tempo. Os rascunhos são conservados ao mudar de segmento ou ao pesquisar; ao premir «Aplicar», todos são validados e aplicados em conjunto. Se uma única descrição não couber no silêncio disponível, nenhuma alteração é aplicada e o Sonarpad regressa à descrição que precisa de ser corrigida.

10. Foi corrigido o caminho de gravação ao criar uma segunda audiodescrição sem fechar a janela: ao selecionar um novo ficheiro de origem, é agora gerado um caminho correspondente ao novo ficheiro, em vez de manter o anterior.

11. Foi adicionada a opção «Agrupar o menu Ferramentas por categoria». Quando está ativa, Ferramentas é organizado em «Leitura e conteúdos», «Multimédia» e «Utilitários»; ao desativá-la, regressa o menu plano.

12. Na enciclopédia Treccani, o controlo de resultados vazio que aparecia antes de uma pesquisa foi removido da interface acessível. Passa a ser mostrado apenas quando existem resultados selecionáveis.

13. Foi adicionado «Converter pasta…» em Ferramentas > Multimédia. É possível converter em lote uma pasta inteira usando os mesmos formatos e parâmetros de «Converter multimédia», por exemplo muitos ficheiros WMA para MP3 numa única operação.

14. A conversão de pastas mostra o progresso ficheiro a ficheiro, propõe uma subpasta «Convertidos», mantém os nomes base, resume eventuais erros e protege contra substituições acidentais e colisões entre nomes de destino.

15. Foi adicionada uma definição, ativa por predefinição, que ao avançar ou recuar num conteúdo multimédia anuncia tanto a posição atual como a duração total num formato natural, por exemplo «1 minuto e 10 segundos de 1 hora, 10 minutos e 10 segundos». Quando desativada, o Sonarpad continua a anunciar apenas a posição atual, como nas versões anteriores.

16. Durante a reprodução, Option+I anuncia apenas a duração total do conteúdo em formato natural. O atalho funciona independentemente da definição que acrescenta a duração total aos anúncios de avanço e retrocesso; nas transmissões em direto é anunciado que o conteúdo está em direto.

17. Em Criar audiodescrição com IA, o motor e a voz deixam de ocupar a janela principal. O novo botão “Ajustar voz” abre uma janela dedicada com motor, voz, velocidade e volume, além do teste da voz; as escolhas são guardadas para as audiodescrições. Se a janela nunca for usada, a velocidade e o volume continuam a herdar as definições gerais como antes.

18. “Reproduzir multimédia em streaming” mostra agora a duração de cada vídeo juntamente com o título. Em “Converter pasta”, os rótulos estão mais claros com “Escolher pasta para converter” e “Pasta de destino”; durante a conversão, “Interromper conversão” termina imediatamente o processo FFmpeg ativo, remove o ficheiro parcial atual e impede o início dos ficheiros seguintes.

19. Adicionada uma proteção de fallback para fontes multicanal problemáticas (por exemplo 5.1, 6.1 ou 7.1): o fluxo normal permanece inalterado e é usado como antes; apenas se o WAV interno estiver ilegível, com formato inesperado ou com quadros PCM desalinhados, o Sonarpad refaz automaticamente essa etapa em estéreo a 48 kHz e tenta novamente, evitando erros de finalização sem afetar os ficheiros que já funcionam.

20. Ao iniciar uma conversão de ficheiro ou de pasta, o VoiceOver anuncia agora «Conversão iniciada», permitindo confirmar imediatamente o início do processo sem navegar até ao indicador de progresso.

21. Melhorada a fiabilidade das fontes RSS: se o feed original de uma publicação falhar ou não devolver artigos, o Sonarpad tenta automaticamente um feed do Google News limitado ao site da mesma publicação e no idioma de notícias selecionado. O feed original permanece guardado e continua a ter prioridade; o fallback também cobre Il Giornale e os principais hosts técnicos de feeds.

22. Corrigido um problema no macOS em que, ao fechar um documento modificado e escolher «Não guardar», o pedido para guardar podia aparecer uma segunda vez. O Sonarpad agora memoriza a confirmação para o evento de fecho atual e pergunta apenas uma vez.


23. “Fontes da comunidade” passa a mostrar sempre todas as fontes disponíveis para o idioma selecionado, incluindo as que já estão na biblioteca. As fontes já importadas são assinaladas como “Já importada”; ao selecionar uma, é perguntado se deseja substituí-la. A substituição atualiza a mesma entrada sem criar duplicados e mantém a pasta em que o utilizador a tinha organizado.

24. Adicionado “Ir para a data” aos Podcasts e ao RaiPlay Sound, seguindo o comportamento da versão móvel. Nos Podcasts, o comando aparece no início do submenu apenas quando o feed contém datas reais; ao escolher uma data é apresentada a lista completa dos episódios desse dia, incluindo os que ficam para além dos primeiros 30 do menu. O RaiPlay Sound mostra um botão contextual “Ir para a data” quando existem conteúdos com data. Os seletores mostram diretamente apenas as datas disponíveis, sem rótulos redundantes, para uma navegação mais limpa com o VoiceOver.

25. Foram adicionados os atalhos Home e End ao leitor multimédia: Home, ou Fn + Seta para a esquerda nos MacBook, vai para o início do ficheiro; End, ou Fn + Seta para a direita, vai para 5 segundos antes do fim. As setas esquerda e direita normais continuam a usar o intervalo de avanço ou recuo configurado.

Versão 0.4.0 - 3 de setembro de 2026

Audiodescrição com IA — nova função principal

- Foi adicionada a opção «Criar audiodescrição com IA» diretamente ao menu Ferramentas. O Sonarpad analisa o áudio para encontrar espaços sem diálogo, gera as descrições com Gemini e utiliza os motores de voz já disponíveis, evitando falar por cima dos diálogos.

- Foi melhorada a sincronização entre o que acontece no vídeo e as descrições, com verificações automáticas dos tempos gerados pelo Gemini.

- «Ativar pausas prolongadas» está desativado por predefinição. Pode ser ativado em conteúdos com muito diálogo ou pouco espaço disponível para permitir descrições mais longas.

- O Sonarpad pode tentar reconhecer personagens e utilizar os seus nomes. Os catálogos de personagens podem ser mantidos entre episódios de uma série para melhorar a continuidade.

- É possível guardar o projeto, editar posteriormente as descrições e voltar a exportar sem ter de gerar tudo novamente com o Gemini.

- Se o processo for interrompido, o Sonarpad conserva o progresso e permite continuar a audiodescrição. Se a quota do Gemini se esgotar, é possível esperar, mudar de modelo ou interromper sem perder o trabalho já concluído.

- A janela permite escolher idioma, nível de detalhe, modelo Gemini, motor de voz e voz, e memoriza as preferências utilizadas. O módulo está disponível nos idiomas suportados pelo Sonarpad para Mac.

- Durante a geração, a interface mostra o progresso, o estado atual e Cancelar; no final, o MP3 pode ser aberto diretamente no leitor interno.

- Melhorada a compatibilidade com vídeos MKV: o Sonarpad lida de forma mais fiável com marcas de tempo irregulares ou ausentes e, sempre que possível, ignora pacotes corrompidos sem interromper a audiodescrição.

- Corrigido um problema que podia fazer falhar a exportação final para MP3 em vídeos com áudio multicanal, como Dolby 5.1. O Sonarpad converte automaticamente o áudio multicanal para estéreo quando necessário para a codificação MP3.

- Quando um vídeo contém várias faixas de áudio, o Sonarpad pergunta qual faixa deve ser utilizada antes do processamento. A caixa de combinação acessível pode ser alterada com as setas; OK inicia a audiodescrição com a faixa selecionada, enquanto Cancelar fecha a janela e devolve o foco ao editor do Sonarpad.

- Adicionada a caixa «Mostrar chave API» junto à chave Gemini. A chave permanece oculta por predefinição e só é mostrada temporariamente enquanto a caixa está ativa; ao reabrir a janela, volta sempre a ficar oculta.

YouTube e streaming

- A experiência do YouTube foi significativamente melhorada, tornando a pesquisa e a navegação mais rápidas e restabelecendo o seu funcionamento correto.

- As opções de qualidade de vídeo estão agora traduzidas: em vez do valor técnico «best», o Sonarpad mostra uma etiqueta clara no idioma da interface.

- O Sonarpad memoriza o último formato escolhido em Guardar mídia. Por exemplo, se MP4 for selecionado, MP4 continuará pré-selecionado na próxima vez que a janela for aberta.


Agradecimentos

- Um agradecimento especial a Leonardo Graziano e Tiziano Ferraro, que testaram em profundidade a função de Audiodescrição com IA e o Sonarpad em geral, contribuindo de forma valiosa para a sua melhoria.

- Um grande agradecimento também ao grupo Tecnologia Accessibile pelo apoio, testes e sugestões.

Versão 0.3.1 - 16 de julho de 2026

- Foi corrigido um problema que impedia o Sonarpad de iniciar quando o menu Rádio continha favoritos, devido a identificadores de menu inválidos no wxWidgets.

- O Sonarpad está agora também disponível em francês, espanhol, português, checo e polaco, além de italiano e inglês.

- Foi adicionada uma definição separada para o Idioma das notícias. Esta definição é independente do idioma da interface e permite que o Sonarpad utilize fontes e serviços adaptados ao idioma selecionado.

- Foi adicionada a funcionalidade Meteorologia, que permite pesquisar uma cidade e consultar as condições atuais, a temperatura, a precipitação, o vento e a humidade, bem como as previsões para hoje, amanhã ou outro dia.

- Foi adicionada a secção Filmes no cinema, com os filmes atualmente em exibição, as próximas estreias, os resumos, as datas de estreia e, quando disponíveis, ligações para os trailers.

- Foi adicionado um calendário acessível ao menu Ferramentas. É possível selecionar qualquer data, consultar feriados, o santo e a frase do dia, criar lembretes e adicionar compromissos diretamente ao Calendário do macOS.

- Foi adicionada a funcionalidade Pesquisa de percursos, que permite calcular trajetos a pé, de bicicleta, de automóvel ou acessíveis a cadeiras de rodas. É possível escolher o percurso mais rápido ou o mais curto e consultar a distância, a duração estimada e as indicações detalhadas.

- Foi adicionada a funcionalidade Converter multimédia, que permite converter ficheiros de áudio e vídeo para vários formatos, incluindo MP3, M4A, M4B, MP4, AVI, MOV, Opus, OGG, FLAC, WAV e AIFF. Também é possível criar um vídeo a partir de um ficheiro de áudio e de uma imagem.

- Foi adicionado o Dicionário de voz. É possível definir palavras ou expressões que o sintetizador de voz deve substituir durante a leitura, permitindo corrigir pronúncias, abreviaturas e nomes específicos.

- A secção Artigos foi ampliada com os comandos Artigos recentes e Partilhar, permitindo regressar rapidamente aos últimos conteúdos lidos e partilhar artigos através dos serviços disponíveis no macOS.

- Foram adicionadas ao menu Artigos as opções Adicionar uma fonte de notícias à comunidade Sonarpad e Fontes de notícias da comunidade Sonarpad. É possível enviar um feed RSS ou um site de notícias e importar fontes partilhadas por outros utilizadores. As fontes são adicionadas e apresentadas de acordo com o Idioma das notícias selecionado.

- Foi melhorada a gestão das fontes de notícias. Alterar o Idioma das notícias passa a carregar as fontes predefinidas adequadas sem remover as fontes adicionadas pessoalmente pelo utilizador.

- A pesquisa de rádios foi ampliada com a navegação por idioma, país e cidade, incluindo os nomes completos e localizados dos países.

- Foi adicionada a possibilidade de enviar uma estação de rádio para a comunidade Sonarpad, indicando o nome, o endereço de transmissão, o idioma e o género.

- Foram adicionadas a gravação de rádio e a gravação de rádio programada. Estas ações estão disponíveis nos resultados da pesquisa e nos favoritos, e as gravações são guardadas diretamente como ficheiros MP3. Depois de abrir uma estação de rádio, também é possível iniciar a gravação premindo a letra R.

- Foi adicionada ao menu Ficheiro uma lista dos documentos de texto abertos recentemente, facilitando a sua reabertura.

- Foi adicionado o modo Só de leitura, útil para consultar um documento sem o modificar acidentalmente.

- Foi adicionado o Conteúdo do livro para ficheiros EPUB que incluem um índice. É possível selecionar um capítulo e ir diretamente para ele.

- Foi adicionada a opção de escolher entre as vozes Microsoft de alta qualidade e as vozes de sistema do macOS.

- Foi adicionada uma opção para ignorar durante a leitura as pausas causadas por linhas vazias.

- Foi adicionada uma definição para escolher quantos segundos avançar ou recuar durante a reprodução multimédia.

- Foi melhorada a acessibilidade das janelas, dos menus e dos controlos, com uma gestão mais coerente do foco, das teclas Enter e Escape e dos atalhos de teclado.

- Foi melhorada a localização das mensagens, dos botões e das janelas de confirmação em todos os idiomas suportados.

- Foi corrigido um problema que impedia a apresentação dos ficheiros multimédia na janela de vídeo do leitor.

- Foram corrigidos numerosos problemas que afetavam a estabilidade, a reprodução multimédia, as gravações de rádio programadas, a gestão das fontes e a compilação no macOS.

- Um agradecimento especial a Leonardo Graziano, Luca Maianti e ao grupo italiano Tecnologia Accessibile pelo apoio contínuo e pelos testes beta constantes.

Versão 0.2.9 - 1 de maio de 2026
- As funcionalidades do YouTube foram estendidas também aos Macs Intel e Catalina.
- A pesquisa no YouTube ficou muito mais rápida.
- A gestão dos resultados do YouTube foi melhorada, colocando canais e listas de reprodução no início.
- Foi adicionada a possibilidade de adicionar e remover canais e listas de reprodução dos favoritos.
- Foi adicionado o botão Pré-visualização da voz nas opções.
- Foi adicionado o botão Selecionar tudo ao remover fontes.
- Foi adicionada uma barra de progresso para a pesquisa na Wikipédia.
- Foi adicionado o canal de TV Videolina.
- As entradas de menu das funcionalidades adicionais foram movidas para Ferramentas, para alinhar o Sonarpad com a versão para Windows.
- Foi corrigido o comportamento em que, por vezes, os programas atualmente no ar não eram mostrados na TV.
- Foram adicionados numerosos canais de TV, organizando a janela em categorias para facilitar a consulta. Também foi adicionado um campo de pesquisa que mostra os resultados da TV pretendida.

Versão 0.2.8 - 29 de abril de 2026
- Foi adicionado o menu Ferramentas com duas novas entradas: Pesquisar e importar da Wikipédia e Reproduzir áudio em streaming.
- Pesquisar e importar da Wikipédia permite pesquisar e importar artigos, lê-los e guardá-los como audiolivros.
- Reproduzir áudio em streaming permite reproduzir conteúdos em streaming, por exemplo do YouTube.
- Na caixa de pesquisa de streaming é possível escrever qualquer conteúdo: o programa irá pesquisá-lo e também poderá abrir canais e listas de reprodução.
- A pesquisa do YouTube não está ativada nos Macs Intel por motivos de incompatibilidade.
- Agradecimento especial a Leonardo Graziano pelo apoio contínuo.
- Nas rádios foi adicionado um botão para ir diretamente para a página selecionada nos resultados, sem ter de usar sempre Ir para a página seguinte.
- O marcador automático foi estendido também aos ficheiros de texto.
- Foi corrigido um problema pelo qual, por vezes, as audiodescrições não eram guardadas devido a problemas de tempo limite.
- Foi adicionada a possibilidade de definir TVs favoritas.
- Na lista de canais de TV foi adicionada a indicação do programa atualmente no ar.
- Foi inserido um guia TV completo, consultável desde o dia anterior até cinco dias após a data atual.

Versão 0.2.7 - 28 de abril de 2026
- Foi melhorado o suporte para ficheiros com diacríticos e codificações diferentes de UTF-8, incluindo suporte para caracteres chineses e outros idiomas internacionais.
- Foi corrigido o problema em que a vírgula, escrita num campo de texto, abria incorretamente as opções.
- A velocidade de leitura foi melhorada: agora também os artigos longos são lidos mais rapidamente e a pausa após os parágrafos foi removida.
- Foi adicionada a possibilidade de abrir com o Sonarpad ficheiros JPG e formatos semelhantes, para permitir OCR também em artigos enviados como imagens ou fotografias.
- Foi adicionada a possibilidade de definir o Sonarpad como programa predefinido.
- A partir de agora o Sonarpad pode abrir não apenas ficheiros de texto, mas também ficheiros de áudio e vídeo, usando o leitor MPV.
- Foi adicionada nas opções a função de marcador automático: se fechar um ficheiro, um podcast ou qualquer conteúdo multimédia, este será reaberto exatamente da posição em que ficou.
- As rádios já não são abertas no Safari, mas reproduzidas diretamente através do leitor do Sonarpad.
- A partir desta versão a app está assinada e já não requer qualquer autorização do utilizador, tornando a instalação mais simples.
- Foi adicionada uma atualização automática do programa que verifica, descarrega e atualiza automaticamente o Sonarpad.
- Foram inseridos os módulos adicionais RaiPlay, Audiodescrições Rai, RaiPlay Sound e canais TV. Para os utilizar será necessário pedir um código ao autor.
- Para obter o código, siga o procedimento indicado pelo programa e envie o e-mail gerado, certificando-se de que ele está realmente presente no correio enviado. Se o procedimento for executado corretamente, o código será recebido dentro de cerca de um minuto.
- O código deve ser introduzido abrindo as opções com Command + , e deslocando-se com VO + seta direita até ao campo Código Sonarpad para funcionalidades adicionais.
- Nota: se, ao abrir uma funcionalidade adicional, por exemplo RaiPlay, aparecer um erro, isso significa provavelmente que o código não foi copiado integralmente.
- Nos módulos Rai foram adicionadas a pesquisa e a consulta de conteúdos, que são reproduzidos através do leitor do Sonarpad.

Versão 0.2.6
- Foi corrigido um erro de wx/macOS que podia apresentar um erro no arranque e os menus ligados foram estabilizados.
- Foi corrigido o atalho Cmd+, para o menu Opções mesmo quando o foco está no editor ou noutros controlos.
- Ao guardar um audiolivro, o foco é agora colocado corretamente no campo de texto e os nomes de ficheiro com ponto já não são cortados.
- Foi adicionado suporte para OPML do Lire com divisão em pastas: as pastas abrem como submenus e as fontes individuais numa janela dedicada.
- A reordenação das fontes de artigos agora gere o novo sistema de pastas com botões Abrir pasta, Pasta principal, Mover para pasta e Mover para fora das pastas.

Versão 0.2.5
- Novas janelas de gravação personalizadas para texto e audiolivros em macOS.
- Os campos de nome de ficheiro agora aceitam corretamente Cmd+V, Cmd+A e os outros comandos de edição.
- O programa lembra a última pasta e o último formato usados para guardar texto e audiolivros.
- Foi adicionada a gravação de audiolivros também em formato M4A e WAV.
- Foi adicionado o menu Rádio com pesquisa por idioma, adicionar aos favoritos, adicionar manualmente uma estação e editar e reordenar favoritos.
- Foi melhorada a gestão das fontes de artigos inseridas como sites: descoberta do feed a partir da página e correção do feed de comentários.
- O fluxo de lançamento macOS foi atualizado para incluir também o artefacto Catalina.

Versão 0.2.4
- Melhorias importantes no OCR de PDF em macOS com a passagem para pdfium e alternativas mais robustas.
- Foi adicionada a exportação M4B em macOS e aperfeiçoada a gravação de texto.
- Foi melhorada a gestão das fontes de artigos e a proteção da atualização quando uma fonte devolve zero itens.
- Foi otimizada a síntese Edge TTS com divisão em blocos e novas tentativas mais fiáveis.
- Foi adicionada e refinada a pipeline Catalina para compilação e empacotamento macOS.

Versão 0.2.2
- Foi melhorado o carregamento de PDFs em macOS com feedback mais claro e uma janela final explícita.
- Ordenação alfabética das fontes de artigos.
- Reparações no texto PDF e melhorias gerais de localização.

Versão 0.2.1
- Foram estabilizados os atalhos e menus macOS para iniciar, pausar, parar e guardar.
- Foi melhorada a abertura externa dos episódios de podcast em macOS.
- Foi corrigida a persistência das opções em macOS.
- Foram reforçados os fluxos de compilação Intel/macOS e a gestão do Xcode.

Versão 0.2.0
- Primeira versão macOS do Sonarpad para Mac.
- Suporte para leitura de texto, artigos e podcasts com síntese de voz.
- Suporte OCR PDF em macOS, descarregamento de atualizações e pacotes DMG dedicados.
- Categorias de podcast hierárquicas e primeiros atalhos globais/macOS.
