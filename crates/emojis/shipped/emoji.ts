// The emoji a page's icon is chosen from beside the icons of the client's
// set, and what is written in a message or a comment and reacted with
// (`reactions.ts`, card 1168): a few hundred that are much used, each with
// the words it is found by (the first its shortcode after `:`), in the
// order they are offered. Written here, nothing fetched. Any other emoji
// is still a page's icon, or a message's, where it is written (`mw page
// icon`, a row's field, typed or pasted); these are only what is offered.
//
// Written here as text, one to a line: the emoji, then its words in
// lowercase, a comma between them, the first of which is what it is called.

const WRITTEN = `
📄 page,document,file,paper
📘 blue book,book,manual,guide,handbook
📗 green book,book,notes
📕 red book,book,closed
📙 orange book,book
📚 books,library,study,learning,reading
📓 notebook,notes,journal
📒 ledger,notebook,accounts
📔 decorated notebook,journal,diary
📝 memo,note,writing,draft,pencil
✏️ pencil,write,edit
🖊️ pen,write,sign
📌 pushpin,pin,important
📎 paperclip,attachment
🔖 bookmark,saved,label
🏷️ label,tag
🗂️ dividers,index,folders,organise
📁 folder,files,directory
📂 open folder,files
🗃️ card box,archive,records
🗄️ cabinet,files,archive
📋 clipboard,checklist,tasks
✅ check,done,complete,yes
☑️ ballot check,done,tick
❌ cross,no,wrong,cancel
⚠️ warning,caution,alert
❗ exclamation,important,alert
❓ question,ask,help
💡 idea,light bulb,tip,insight
🔍 search,find,magnifier,look
🔎 search right,find,inspect
🔑 key,secret,access,password
🔒 lock,private,secure
🔓 unlocked,open,public
🛡️ shield,security,protect
⚙️ gear,settings,config,setup
🔧 wrench,tool,fix,maintenance
🔨 hammer,build,tool
🛠️ tools,build,repair
🧰 toolbox,tools,kit
🧪 test tube,test,experiment,lab
🔬 microscope,science,research
🧬 dna,biology,genetics
⚗️ alembic,chemistry
🧮 abacus,maths,count,calculate
📐 triangle ruler,geometry,maths,design
📏 ruler,measure,length
🧭 compass,direction,navigation
🗺️ map,world,plan,roadmap
📍 round pin,location,place
🚀 rocket,launch,ship,release,space
🛸 flying saucer,ufo,space
🛰️ satellite,space,orbit
✈️ airplane,travel,flight
🚗 car,drive,travel
🚲 bicycle,bike,ride
🚢 ship,boat,sail
⚓ anchor,port,harbour
🏁 chequered flag,finish,race,done
🚩 red flag,flag,issue,problem
🎯 target,goal,aim,bullseye
🏆 trophy,win,prize,award
🥇 first place,gold,medal,winner
🎖️ medal,military,honour
⭐ star,favourite,highlight
🌟 glowing star,shine,special
✨ sparkles,new,magic,shiny
🔥 fire,hot,urgent,burn
⚡ lightning,fast,power,energy,zap
💥 collision,boom,crash
💧 droplet,water,drop
🌊 wave,ocean,sea,water
🌈 rainbow,colour,pride
☀️ sun,sunny,day,weather
🌙 crescent moon,night,moon
☁️ cloud,weather,cloudy
⛅ sun behind cloud,weather
🌧️ rain,weather,rainy
❄️ snowflake,cold,winter,ice
🌍 globe europe africa,world,earth,global
🌎 globe americas,world,earth
🌏 globe asia,world,earth
🌐 globe meridians,web,internet,network
🪐 ringed planet,saturn,space
🌱 seedling,grow,new,start,plant
🌿 herb,leaf,plant
🍀 four leaf clover,luck
🌳 tree,deciduous,nature
🌲 evergreen,pine,tree
🌵 cactus,desert,plant
🌸 cherry blossom,flower,spring
🌻 sunflower,flower,summer
🌹 rose,flower,love
🍁 maple leaf,autumn,fall
🍄 mushroom,fungus
🐛 bug,insect,caterpillar,defect
🐞 lady beetle,bug,ladybird
🦋 butterfly,change,transform
🐝 bee,honeybee,busy,work
🐢 turtle,slow,tortoise
🐇 rabbit,fast,bunny
🦊 fox,clever
🐱 cat,kitten,pet
🐶 dog,puppy,pet
🦉 owl,wise,night
🐙 octopus,many arms
🦀 crab,rust
🐍 snake,python
🐳 whale,docker,big
🐘 elephant,memory,big,postgres
🦄 unicorn,rare,magic
🐉 dragon,myth,legend
🦕 dinosaur,old,legacy
🍎 red apple,fruit,apple
🍋 lemon,fruit,sour
🍕 pizza,food,slice
🍔 burger,food
🍰 cake,dessert,party
☕ coffee,hot drink,break,cafe
🍵 tea,green tea,cup
🍺 beer,drink,pub
🍷 wine,drink,glass
🎉 party popper,tada,celebrate,party,launch
🎊 confetti,celebrate
🎁 gift,present,birthday
🎈 balloon,party,birthday
🎂 birthday cake,birthday
🎄 christmas tree,holiday
🎃 jack o lantern,halloween
🎨 palette,art,design,colour,paint
🖌️ paintbrush,paint,art
🖼️ framed picture,picture,image,art
📷 camera,photo,picture
🎥 film camera,video,movie
🎬 clapper board,film,scene,action
🎭 performing arts,theatre,drama,masks
🎵 musical note,music,song
🎶 musical notes,music
🎧 headphones,audio,listen
🎤 microphone,talk,speak,podcast
🎮 video game,game,play,controller
🕹️ joystick,game,arcade
🎲 die,dice,random,game,chance
🧩 puzzle,piece,plugin,extension
♟️ chess pawn,strategy,chess
🃏 joker,card,wild
📺 television,tv,screen
📻 radio,broadcast
💻 laptop,computer,code,dev
🖥️ desktop computer,screen,monitor
⌨️ keyboard,type,input
🖱️ mouse,click,pointer
🖨️ printer,print
📱 phone,mobile,smartphone
☎️ telephone,phone,call
💾 floppy disk,save,disk
💿 optical disc,cd,disc
🧱 brick,building block,wall
🏗️ construction,build,crane,work in progress
🏠 house,home
🏡 house with garden,home
🏢 office building,office,company,work
🏭 factory,industry,production,build
🏛️ classical building,institution,government
🏰 castle,fortress
⛺ tent,camping
🗽 statue of liberty,freedom
🗻 mount fuji,mountain
⛰️ mountain,peak,climb
🏔️ snow capped mountain,mountain
🏝️ desert island,island,holiday
🛤️ railway track,track,path,roadmap
🛣️ motorway,road,highway
🚦 traffic light,status,signal
🚧 construction sign,work in progress,wip,blocked
🔔 bell,notification,alert
📣 megaphone,announce,announcement
📢 loudspeaker,announce,public
💬 speech balloon,chat,comment,talk,discussion
💭 thought balloon,think,idea
🗨️ left speech bubble,chat
🗣️ speaking head,speak,talk
✉️ envelope,mail,email,letter
📧 e-mail,email,mail
📨 incoming envelope,inbox,mail
📬 open mailbox,inbox,mail
📦 package,box,parcel,release,shipping
🗳️ ballot box,vote,poll
📅 calendar,date,schedule,day
📆 tear off calendar,date,plan
🗓️ spiral calendar,schedule,plan
⏰ alarm clock,time,alarm,reminder
⏱️ stopwatch,timer,time,speed
⌛ hourglass,time,waiting
⏳ hourglass flowing,time,pending
🕐 one o clock,time,clock
📈 chart increasing,growth,up,trend,stats
📉 chart decreasing,down,decline
📊 bar chart,stats,data,report,analytics
💹 chart yen,market,finance
💰 money bag,money,budget,finance
💵 dollar,money,cash
💶 euro,money,cash
💷 pound,money,cash
💳 credit card,payment,card,billing
🧾 receipt,invoice,bill
🏦 bank,finance,money
⚖️ balance scale,law,legal,justice,balance
📜 scroll,history,document,old
🔗 link,url,chain,connect
🧲 magnet,attract
🔋 battery,power,charge,energy
🔌 electric plug,plug,connect,power
💎 gem,diamond,valuable,precious
👑 crown,king,queen,lead
🎓 graduation cap,education,learning,school
🏫 school,education
👤 bust,person,user,profile
👥 busts,people,team,users,group
👋 waving hand,hello,welcome,hi
👍 thumbs up,+1,yes,ok,approve,like,agreed
👎 thumbs down,-1,no,dislike
👏 clapping,applause,well done
🙌 raising hands,celebrate,hooray
🙏 folded hands,pray,please,thanks
🤝 handshake,deal,agreement,partner
💪 flexed biceps,strong,strength
✋ raised hand,stop,wait
👀 eyes,look,watch,review
🧠 brain,think,mind,smart,knowledge
❤️ red heart,love,heart,favourite
🧡 orange heart,heart
💛 yellow heart,heart
💚 green heart,heart
💙 blue heart,heart
💜 purple heart,heart
🖤 black heart,heart
💔 broken heart,sad
😀 grinning face,happy,smile
😃 grinning face big eyes,happy
😄 grinning face smiling eyes,happy,joy
😁 beaming face,grin
😂 tears of joy,laugh,funny
🙂 slightly smiling face,smile
😉 winking face,wink
😊 smiling face,blush,happy
😍 heart eyes,love
🤔 thinking face,think,hmm,question
🤓 nerd face,geek,smart
😎 sunglasses,cool
🤯 exploding head,mind blown,wow
😴 sleeping face,sleep,tired
😢 crying face,sad,tear
😡 pouting face,angry,mad
😱 screaming face,fear,shock
🥳 partying face,party,celebrate
😆 laughing,grinning squinting,funny
🤣 rolling on the floor laughing,rofl,lol,funny
😅 grinning sweat,phew,relief,nervous
🙃 upside down face,silly,irony
😇 smiling halo,innocent,angel
🥰 smiling hearts,love,adore
😘 blowing a kiss,kiss,love
😮 open mouth,surprised,wow,oh
😕 confused face,confused,unsure
🙁 frowning face,sad,unhappy
😭 loudly crying,sob,sad
😬 grimacing,awkward,eek
🤗 hugging face,hug,thanks
🤷 shrug,dunno,whatever
🤦 facepalm,doh,oops
👌 ok hand,ok,perfect,fine
✌️ victory hand,peace,victory
🤞 crossed fingers,luck,hope
👆 pointing up,this,above
👉 pointing right,next,look
🙈 see no evil,oops,embarrassed
🤖 robot,bot,agent,automation,ai
👾 alien monster,game,space invader
👻 ghost,spooky
💀 skull,dead,danger
🧙 mage,wizard,magic
🦸 superhero,hero
🕵️ detective,investigate,spy
🧑‍💻 technologist,developer,coder,programmer
🧑‍🔬 scientist,research,lab
🧑‍🎨 artist,painter,design
🧑‍🏫 teacher,education,teach
🧑‍🚀 astronaut,space
🔴 red circle,red,stop
🟠 orange circle,orange
🟡 yellow circle,yellow
🟢 green circle,green,go,ok
🔵 blue circle,blue
🟣 purple circle,purple
⚫ black circle,black
⚪ white circle,white
🟥 red square,red
🟩 green square,green
🟦 blue square,blue
🔺 red triangle,up
🔷 blue diamond,diamond
♻️ recycling,recycle,reuse
🔄 arrows counterclockwise,refresh,sync,repeat
➡️ right arrow,next,forward
⬆️ up arrow,up
⬇️ down arrow,down
🔀 shuffle,random,mix
➕ plus,add
➖ minus,remove
♾️ infinity,forever,loop
💯 hundred points,perfect,score
🆕 new button,new
🆗 ok button,ok
🆘 sos,help,emergency
ℹ️ information,info,about
🔞 no one under eighteen,adult
🚫 prohibited,no,forbidden,blocked
⛔ no entry,stop,blocked
☢️ radioactive,danger
🏳️ white flag,surrender,flag
🏴 black flag,flag
`;

/** Each emoji offered, with the words it is found by: what it is called first. */
export const EMOJI: [string, string][] = WRITTEN.trim()
  .split('\n')
  .map((line) => {
    const at = line.indexOf(' ');
    return [line.slice(0, at), line.slice(at + 1)];
  });

/** What an emoji offered is called, to whoever reads it or hears it read out: the first of its words; one not offered is called by itself. */
export function calledEmoji(emoji: string): string {
  const words = EMOJI.find(([one]) => one === emoji)?.[1];
  if (!words) return emoji;
  const called = words.split(',')[0]!;
  return called.charAt(0).toUpperCase() + called.slice(1);
}

/**
 * The emoji found by what was typed, in the order they are offered:
 * those that one of whose words begins with every word typed come first,
 * then those whose words hold each anywhere. With nothing typed, all of
 * them; an emoji typed itself is found too.
 */
export function emojiFound(typed: string): string[] {
  const words = typed.toLowerCase().split(/[\s,]+/).filter(Boolean);
  if (words.length === 0) return EMOJI.map(([one]) => one);
  const begun: string[] = [];
  const within: string[] = [];
  for (const [emoji, said] of EMOJI) {
    if (words.length === 1 && words[0] === emoji) return [emoji];
    const by = said.split(/[\s,]+/);
    if (words.every((word) => by.some((one) => one.startsWith(word)))) begun.push(emoji);
    else if (words.every((word) => said.includes(word))) within.push(emoji);
  }
  return [...begun, ...within];
}
